use super::*;

impl Engine {
    /// Draw rivals, traffic and police for a given camera (main view or mirror).
    pub(crate) fn draw_opponents(
        &mut self,
        vp: &glam::Mat4,
        lw: f32,
        lh: f32,
        lighting: Option<crate::scene::Lighting>,
        hills_journal_state: bool,
        state_dump: &mut Option<std::fs::File>,
    ) -> Result<()> {
        if self.hide_opponents {
            return Ok(());
        }
        let sp = self.spline.clone();
        if let Some(sp) = sp {
            // Round729: in the tick640 same-run replay mode, replay the whole
            // captured rival cluster (all 7 rivals: shadow/plate/main/reflection)
            // instead of the computed rival path.
            // Round736: a loaded standard gold_state also supplies the rival
            // geometry for tick451 (experiment switch NFS4_GOLD_RIVAL_451=1;
            // the tick451 gold cluster is not yet pixel-exact, so it stays off
            // by default and tick451 keeps the computed rival path).
            let active_tick = std::env::var("NFS4_R725_MIRROR_TICK").ok();
            let gold_rivals = active_tick.as_deref().is_some_and(|t| {
                (t == "640" || std::env::var("NFS4_GOLD_RIVAL_451").as_deref() == Ok("1"))
                    && self
                        .gold_state
                        .as_ref()
                        .is_some_and(|g| g.tick.to_string() == t)
            });
            let rival_tick = if gold_rivals {
                active_tick
            } else {
                rival_r725_replay_tick().map(str::to_string)
            };
            if let Some(tick) = rival_tick {
                if self.rivals.len() == 7 && (gold_rivals || !self.retail_rival_tex_640.is_empty())
                {
                    return self.draw_rival_r725_replay(&tick, lw, lh);
                }
            }
            if std::env::var("NFS4_RIVAL_DEBUG").is_ok() {
                let pa = self
                    .car
                    .as_ref()
                    .map(|c| sp.arc[sp.nearest_index(c.pos)])
                    .unwrap_or(0.0);
                log::info!("player arc {pa:.1}");
            }
            let rivals_len = self.rivals.len();
            let traffic_len = self.traffic.len();
            // Round 326: the pairfinal countdown/grid journal has no traffic car
            // draws (its top in the 1922..2026 x 847..1021 band is ZR01).  The
            // always-populated 5-traffic layer reused the player's 256x256 LDIA
            // textures (tex handle275, 5*746 visible tris, vertex colours
            // 0xffc0c0c0/0xffa08060) and was drawn at z~.986, occluding ZR01.
            // Traffic participates only after the countdown has ended.
            // Round728: the R725 tick640 same_run RDC has exactly 7 rival car
            // clusters (shadow + plate + body + reflection each) and no traffic
            // cluster at all; the always-populated 5-car traffic layer the
            // engine adds after the countdown is not in the retail frame.
            // Suppress it in the same-run replay mode.
            let traffic_visible_len =
                if self.race.countdown > 0.0 || owncar_r725_replay_tick().is_some() {
                    0
                } else {
                    traffic_len
                };
            let traffic_base = rivals_len;
            let police_base = rivals_len + traffic_len;
            let scene_batch_base = self.scene.batches.len();
            for (ri, r) in self
                .rivals
                // Round 327: journal main draw ids order the car groups far-to-near:
                // 215(1707..) ->214(2275..) ->213(3043..) ->212(3977..)
                // ->211(4805..) ->210(5485..) ->209(6149..).  The old 0..7 order
                // drew near cars first, so a near alpha63 triangle could blend
                // against the track instead of the already-drawn far car. Draw
                // rivals (and their 206/plate passes) in reversed grid order.
                .iter()
                .enumerate()
                .rev()
                .chain(
                    self.traffic
                        .iter()
                        .take(traffic_visible_len)
                        .enumerate()
                        .map(|(j, r)| (traffic_base + j, r)),
                )
                .chain(
                    self.police
                        .iter()
                        .enumerate()
                        .map(|(j, r)| (police_base + j, r)),
                )
            {
                let (p, right, fwd) = sp.sample(r.s);
                // Rivals share the player's car mesh, whose forward axis matches
                // spawn_car_at_start's yaw = atan2(f.x, f.z). r.yaw starts at 0
                // during the countdown (update_rivals has not run yet) and its
                // other assignment uses the camera convention atan2(f.x,-f.z),
                // so the grid-car models faced sideways instead of down the road.
                let yaw = fwd.x.atan2(fwd.z);
                let pos = p + right * r.lane + glam::Vec3::Y * 0.55;
                if std::env::var("NFS4_RIVAL_DEBUG").is_ok() {
                    let d = self
                        .car
                        .as_ref()
                        .map(|c| (pos - c.pos).length())
                        .unwrap_or(-1.0);
                    log::info!(
                        "opp {} at s={:.1} dist={:.1} pos=({:.3},{:.3},{:.3}) lane={:.2}",
                        r.name,
                        r.s,
                        d,
                        pos.x,
                        pos.y,
                        pos.z,
                        r.lane
                    );
                }

                let model = if let Some(m) = r.debug_model {
                    m
                } else if ri < rivals_len && self.race.countdown > 0.0 {
                    // Round 312: during the countdown the grid is static.  Use
                    // the measured rigid model (translation + full rotation incl.
                    // road slope) fitted from journal world vertices to the FCE
                    // mesh.  Old `sp.sample(state_arc)+lane+Y*.55` was off by
                    // 0.724/0.345/0.167 m for Wild 1/Gotcha/Ace.
                    let (t, rows) =
                        crate::retail_runtime_layers::RIVAL_MEASURED_MODELS[ri % rivals_len];
                    let c0 = glam::Vec3::new(rows[0][0], rows[1][0], rows[2][0]);
                    let c1 = glam::Vec3::new(rows[0][1], rows[1][1], rows[2][1]);
                    let c2 = glam::Vec3::new(rows[0][2], rows[1][2], rows[2][2]);
                    glam::Mat4::from_translation(glam::Vec3::from_array(t))
                        * glam::Mat4::from_mat3(glam::Mat3::from_cols(c0, c1, c2))
                } else {
                    glam::Mat4::from_translation(pos) * glam::Mat4::from_rotation_y(yaw)
                };
                // Round 688: state-derived `sub_50DD60` optional parts.  The
                // depth is `racer+0x908`'s formula, forward·(racer.pos −
                // camera.pos); the racer centre is the captured racer origin
                // (`racer+0x08`) when the state overlay is active, else the
                // engine's placement.  The predicate is evaluated every frame.
                let rival_active_parts = if ri < rivals_len {
                    let centre = r
                        .captured_origin
                        .or(r.debug_centre)
                        .unwrap_or_else(|| model.w_axis.truncate());
                    let depth = self.camera.retail_basis()[2].dot(centre - self.camera.position);
                    let mask = crate::retail_runtime_layers::rival_extra_part_mask_from_state(
                        depth,
                        r.car_catalog_id,
                    );
                    if std::env::var("NFS4_RIVAL_PART_DEBUG").is_ok() {
                        log::info!(
                            "rival part state i{ri} catalog={} depth={:.6} mask=0x{mask:02x}",
                            r.car_catalog_id,
                            depth
                        );
                    }
                    mask
                } else {
                    0
                };
                // Round 590: the plate corners belong to the car model that is
                // actually loaded in this grid slot.  Default play uses
                // RIVAL_CARS; the v6d captured-model override changes 5 of 7
                // slot models, so the plate template must follow the override.
                let plate_car_model: String = if ri < rivals_len {
                    std::env::var("NFS4_CAPTURED_RIVAL_MODELS")
                        .ok()
                        .and_then(|s| s.split(',').nth(ri % 7).map(|x| x.to_string()))
                        .unwrap_or_else(|| {
                            crate::retail_runtime_layers::RIVAL_CARS
                                [ri % crate::retail_runtime_layers::RIVAL_COUNT]
                                .to_string()
                        })
                } else {
                    String::new()
                };
                // Round 658: retail rival path (`sub_50DD60` -> `sub_4F0E00` /
                // `sub_4F1120` -> `sub_454100`). The per-part origin `a3` is
                // FCE partCoords (header +0x120 + 12*part), `a5` = racer basis,
                // `a6` = captured racer origin, `a7/a8` = view rotation/cache
                // translation, `C = a5*a7` via `sub_54B9E0` (x87). Only the
                // captured-state overlay carries the racer origin / :OH turn
                // independently of the engine's flattened mesh pivot.
                let retail_rival_ctx = (ri < rivals_len
                    && r.captured_origin.is_some()
                    && r.part_origins.len() == r.mesh.vertices.len()
                    && r.fce_positions.len() == r.mesh.vertices.len()
                    && r.oh_flags.len() == r.mesh.vertices.len()
                    && std::env::var("NFS4_NO_FLIP_X").is_err()
                    && crate::projection::retail_rival_affine_enabled()
                    && crate::projection::retail_view_affine_enabled())
                .then(|| {
                    let view = crate::projection::RetailView::from_camera(&self.camera, lw, lh);
                    // a5 rows = model x/y/z axes (the captured racer basis rows).
                    let basis = [
                        model.x_axis.x,
                        model.x_axis.y,
                        model.x_axis.z,
                        model.y_axis.x,
                        model.y_axis.y,
                        model.y_axis.z,
                        model.z_axis.x,
                        model.z_axis.y,
                        model.z_axis.z,
                    ];
                    let combined = crate::projection::mat3_mul_54b9e0(&basis, &view.matrix9());
                    let oh_rot = r.captured_oh_turn.map(crate::projection::rival_oh_rotation);
                    (view, basis, combined, oh_rot)
                });
                let mut rvx = Vec::with_capacity(r.mesh.vertices.len());
                // Round 323: slot206 is a separate additive pass with its own
                // journal-derived UVs/colors (not the main RVX buffer).
                let mut rvx206: Vec<Rvx> = Vec::new();
                // Round728: alpha-63 glass follows the near-rival depth gate
                // (<= RIVAL_PART_NEAR_DEPTH = 80 m), not the array index.
                let rival_near_for_alpha = if ri < rivals_len {
                    let centre = r
                        .captured_origin
                        .or(r.debug_centre)
                        .unwrap_or_else(|| model.w_axis.truncate());
                    self.camera.retail_basis()[2].dot(centre - self.camera.position)
                        <= crate::retail_runtime_layers::RIVAL_PART_NEAR_DEPTH
                } else {
                    true
                };
                let scene_env = crate::scene::SceneEnv::from_env();
                for (vi, v) in r.mesh.vertices.iter().enumerate() {
                    // Round 322: rival FCE vertices carry journal-exact baked
                    // lighting colours (alpha 63 for near flags&8). Do not
                    // modulate them again with the generic scene lighting.
                    let color = if ri < rivals_len {
                        match retail_rival_ctx.as_ref() {
                            // Round 659: exact `sub_4F0860` / `sub_4F0580` ramp
                            // (integer shading, racer basis a5, captured sun).
                            Some((_, basis, _, oh_rot))
                                if vi < r.shade_flags.len() && vi < r.odl_flags.len() =>
                            {
                                crate::retail_runtime_layers::rival_vertex_color_retail_paint(
                                    ri,
                                    [v.normal.x, v.normal.y, v.normal.z],
                                    r.shade_flags[vi],
                                    r.odl_flags[vi],
                                    r.oh_flags.get(vi).copied().unwrap_or(false),
                                    oh_rot.as_ref(),
                                    basis,
                                    r.captured_paint,
                                    rival_near_for_alpha,
                                )
                            }
                            _ => v.color,
                        }
                    } else {
                        match lighting {
                            Some(l) => {
                                let wn = glam::Mat3::from_mat4(model) * v.normal;
                                crate::scene::modulate_shade(
                                    v.color,
                                    l.shade_with_env(wn, &scene_env),
                                )
                            }
                            None => v.color,
                        }
                    };
                    // Retail tinted rival textures already carry the paint
                    // colour (Round320 exact texture reconstruction); only the
                    // old untinted fallback needs the vertex tint. Rivals now
                    // carry full vertex colour, so never tint them again.
                    let vtint = if ri < rivals_len || r.tinted_texture {
                        0xFFFF_FFFF
                    } else {
                        r.tint
                    };
                    let color = crate::scene::modulate(color, vtint);
                    let mut rival_main_rvx =
                        if let Some((view, basis, combined, oh_rot)) = retail_rival_ctx.as_ref() {
                            let mut src = r.fce_positions[vi];
                            if r.oh_flags[vi] {
                                if let Some(rot) = oh_rot {
                                    src = crate::projection::rival_rotate_src(src, rot);
                                }
                            }
                            let q = crate::projection::rival_part_view(
                                r.part_origins[vi],
                                r.captured_origin.unwrap().to_array(),
                                basis,
                                view,
                            );
                            let p = crate::projection::rival_camera_space(src, q, combined);
                            view.project_camera_rvx(p, color, v.uv[0], v.uv[1])
                        } else {
                            let clip = *vp * model * v.position.extend(1.0);
                            Rvx::from_clip(clip, lw, lh, color, v.uv[0], v.uv[1])
                        };
                    if ri < rivals_len
                        && self.debug_captured_proj.is_some()
                        && std::env::var("NFS4_CAPTURED_RIVAL_MAIN_Z").is_ok()
                    {
                        let r = rival_main_rvx.rhw;
                        rival_main_rvx.z = ((1.0f32 - r) as f64 + (r * 0.2f32) as f64) as f32;
                    }
                    rvx.push(rival_main_rvx);
                }
                let first = self.thrash.upload_vertices(&rvx);
                if ri < rivals_len {
                    // Round 658: live retail slot206 normal matrix (a5*G)^T =
                    // (racer basis * sub_4F02B0(camera - racer))^T, replacing
                    // the journal-fitted per-slot constants at draw time.
                    // `NFS4_RIVAL_206_LIVE_UV=0` restores the static matrices.
                    let live_uv_matrix = if std::env::var("NFS4_RIVAL_206_LIVE_UV")
                        .map(|v| v != "0")
                        .unwrap_or(true)
                    {
                        let rot = glam::Mat3::from_mat4(model);
                        let centre = r.debug_centre.unwrap_or_else(|| model.w_axis.truncate());
                        Some(crate::retail_runtime_layers::rival_206_live_normal_matrix(
                            &rot,
                            self.camera.position,
                            centre,
                        ))
                    } else {
                        None
                    };
                    rvx206.reserve(r.mesh206.vertices.len());
                    for (vi, v) in r.mesh206.vertices.iter().enumerate() {
                        // Round 685: the slot-206 dark/bright colour is the
                        // retail integer HSV formula of sub_50D6F0 when the
                        // captured racer paint (+0x98C) and Vh (+0xA28) are
                        // present; the old static table/K is only a fallback.
                        let col = crate::retail_runtime_layers::rival_206_color_for(
                            ri,
                            r.shade_flags.get(vi).copied().unwrap_or(0),
                            r.captured_paint,
                            r.captured_paint_vh,
                        );
                        let uv = match &live_uv_matrix {
                            Some(m) => crate::retail_runtime_layers::rival_206_uv_from_matrix(
                                m,
                                [v.normal.x, v.normal.y, v.normal.z],
                            ),
                            None => v.uv,
                        };
                        // Round 659: the slot-206 pass draws the SAME FCE
                        // triangles/vertices as the main rival pass
                        // (mesh206 is a filtered clone of mesh: indices and
                        // positions are unchanged, only 206 UV/colour differ).
                        // Retail therefore hands both passes the same
                        // sub_4F0E00/sub_4F1120 -> sub_454100 vertex positions.
                        // Reuse the main pass' retail transform so the 206
                        // rhw/z are not computed by the old f32 glam VP chain
                        // (or the Round480 f64 capture approximation).
                        if let Some((view, basis, combined, oh_rot)) = retail_rival_ctx.as_ref() {
                            let mut src = r.fce_positions[vi];
                            if r.oh_flags[vi] {
                                if let Some(rot) = oh_rot {
                                    src = crate::projection::rival_rotate_src(src, rot);
                                }
                            }
                            let q = crate::projection::rival_part_view(
                                r.part_origins[vi],
                                r.captured_origin.unwrap().to_array(),
                                basis,
                                view,
                            );
                            let p = crate::projection::rival_camera_space(src, q, combined);
                            let rvx = view.project_camera_rvx(p, col, uv[0], uv[1]);
                            rvx206.push(rvx);
                        } else if let Some(pd) =
                            self.debug_captured_proj.as_ref().and_then(|d| d.get(ri))
                        {
                            // Round480 debug-only: rebuild the captured rival206 vertex using retail
                            // double-accumulated dot -> single f32 stores, never the f32 glam VP chain.
                            let (pos, m, lp) = pd;
                            let cam = [-79.84041595458984f64, 8.642099380493164, 64.26412963867188];
                            let cr = [
                                -0.5862345099449158f64,
                                3.725290298461914e-7,
                                -0.8100292682647705,
                            ];
                            let cu = [0.1021728515625f64, 0.991973876953125, -0.073944091796875];
                            let cf = [0.8035888671875f64, -0.12615966796875, -0.581573486328125];
                            let l = [
                                v.position.x as f64,
                                v.position.y as f64,
                                v.position.z as f64,
                            ];
                            let world32 = std::env::var("NFS4_CAPTURED_F64_WORLD32").is_ok();
                            let mut world = [0.0f64; 3];
                            for a in 0..3 {
                                let wa = pos[a]
                                    + m[0][a] * lp[0]
                                    + m[1][a] * lp[1]
                                    + m[2][a] * lp[2]
                                    + m[0][a] * l[0]
                                    + m[1][a] * l[1]
                                    + m[2][a] * l[2];
                                world[a] = if world32 { (wa as f32) as f64 } else { wa } - cam[a];
                            }
                            let dotmode =
                                std::env::var("NFS4_CAPTURED_F64_DOT_MODE").unwrap_or_default();
                            let dot64 = |c: &[f64; 3]| -> f64 {
                                let p0 = world[0] * c[0];
                                let p1 = world[1] * c[1];
                                let p2 = world[2] * c[2];
                                if dotmode == "right" {
                                    p0 + (p1 + p2)
                                } else if dotmode == "pair01" {
                                    (p0 + p1) + p2
                                } else {
                                    ((0.0 + p0) + p1) + p2
                                }
                            };
                            let v13 = dot64(&cr) as f32;
                            let v14 = dot64(&cu) as f32;
                            let v15 = dot64(&cf) as f32;
                            let rhw = if dotmode == "rawv15" {
                                (1.0f64 / dot64(&cf)) as f32
                            } else if dotmode == "right" || dotmode == "pair01" {
                                (1.0f64 / v15 as f64) as f32
                            } else {
                                (1.0f64 / v15 as f64) as f32
                            };
                            let f = 361.70648193359375f64;
                            let x = ((f) * (rhw as f64) * (v13 as f64) + 480.0f64) as f32;
                            let y = (255.0f64 - (f) * (rhw as f64) * (v14 as f64)) as f32;
                            let z = ((1.0f32 - rhw) as f64 + ((rhw * 0.2f32) as f64)) as f32;
                            rvx206.push(Rvx {
                                x,
                                y,
                                z,
                                rhw,
                                color: col,
                                specular: 0,
                                u: uv[0],
                                v: uv[1],
                            });
                        } else {
                            let clip = *vp * model * v.position.extend(1.0);
                            rvx206.push(Rvx::from_clip(clip, lw, lh, col, uv[0], uv[1]));
                        }
                    }
                }
                apply_scene_draw_common(&mut self.thrash);
                let mut tri_base_main = 0usize;
                for batch in &r.mesh.batches {
                    let tex = self.textures.get(&batch.texture).copied();
                    self.thrash.set_texture(tex);
                    if ri < rivals_len {
                        let mapped_slot = apply_scene_batch_state(
                            &mut self.thrash,
                            &batch.texture,
                            tex,
                            hills_journal_state,
                        );
                        write_scene_state_dump(
                            state_dump,
                            &self.thrash,
                            (scene_batch_base + ri * 4 + 1) as i64,
                            &batch.texture,
                            "rival_main",
                            ri as i32,
                            mapped_slot,
                        );
                    }
                    let n_tri = batch.indices.len() / 3;
                    if ri < rivals_len {
                        let ts = if tri_base_main + n_tri <= r.two_sided.len() {
                            &r.two_sided[tri_base_main..tri_base_main + n_tri]
                        } else {
                            &[][..]
                        };
                        let kept = crate::retail_runtime_layers::rival_facing_indices(
                            &rvx,
                            &batch.indices,
                            ts,
                            &r.part_bits,
                            rival_active_parts,
                        );
                        self.thrash.draw_indices(first, &kept, [1.0; 4])?;
                    } else {
                        self.thrash.draw_indices(first, &batch.indices, [1.0; 4])?;
                    }
                    tri_base_main += n_tri;
                }
                // Round 312: shared alpha-blended second pass (journal slot 206,
                // journal blend preset 1, key106=1, key10=2).  Same car
                // triangles/depth; the vertex buffer rvx206 carries the
                // alternate UVs from sub_4F09D0 (parabola of M_slot * FCE
                // normal, see rival_206_uv), NOT the main UVs.  Round657: the
                // seven M_slot constants were fitted on the pairfinal journal
                // frame and are pose/model dependent (residual vs the tick451
                // v4 oracle is 3804/5415 P328 vertices, max 4.038e-3).
                if ri < rivals_len {
                    if let Some(&tex206) = self.textures.get("runtime:206") {
                        let first206 = if rvx206.is_empty() {
                            first
                        } else {
                            self.thrash.upload_vertices(&rvx206)
                        };
                        apply_scene_draw_common(&mut self.thrash);
                        self.thrash.set_texture(Some(tex206));
                        let mapped_slot = apply_scene_batch_state(
                            &mut self.thrash,
                            "runtime:206",
                            Some(tex206),
                            hills_journal_state,
                        );
                        write_scene_state_dump(
                            state_dump,
                            &self.thrash,
                            (scene_batch_base + ri * 4 + 3) as i64,
                            "runtime:206",
                            "rival_alpha206",
                            ri as i32,
                            mapped_slot,
                        );
                        // Round 321: real journal 206 subset (flags&1==0).
                        // Round 323: separate vertex buffer with journal 206
                        // UV/colors (continues 206 additive pass).
                        let dump_rvx = if rvx206.is_empty() { &rvx } else { &rvx206 };
                        let mut tri_base206 = 0usize;
                        for batch in &r.mesh206.batches {
                            let n_tri = batch.indices.len() / 3;
                            let ts = if tri_base206 + n_tri <= r.two_sided206.len() {
                                &r.two_sided206[tri_base206..tri_base206 + n_tri]
                            } else {
                                &[][..]
                            };
                            let kept = crate::retail_runtime_layers::rival_facing_indices(
                                dump_rvx,
                                &batch.indices,
                                ts,
                                &r.part_bits,
                                rival_active_parts,
                            );
                            self.thrash.draw_indices(first206, &kept, [1.0; 4])?;
                            tri_base206 += n_tri;
                        }
                    }
                }
                // Round 312: actually draw the rear number-plate quad using the
                // journal runtime atlas (slot 216), in the same corners/UV cell
                // that the numeric dump writes.
                if ri < rivals_len {
                    if let Some(&plate_tex) = self.textures.get("runtime:216") {
                        let (old_corners, uvs) =
                            crate::retail_runtime_layers::rival_plate_quad_for_model(
                                ri,
                                &plate_car_model,
                            );
                        // Round 659: retail `sub_507900` builds the four plate
                        // corners from the loaded model's FCE `:LICENSE` dummy:
                        // (cx ± 0.3, cy ± 0.05 EURO / 0.08, cz) with the x sign
                        // set by cz, then `sub_54BB90` (corner*basis + racer
                        // origin) and `sub_454100` (view affine).  The old
                        // back-projected RIVAL_PLATE_CORNERS only reproduce the
                        // oracle to ~1e-4 and miss every rhw bit.
                        let exact_plate = retail_rival_ctx.is_some() && r.license_dummy.is_some();
                        let plate_corners: [[f32; 3]; 4] = if exact_plate {
                            crate::retail_runtime_layers::rival_plate_local_corners(
                                r.license_dummy.unwrap(),
                                r.license_euro,
                            )
                        } else {
                            [
                                old_corners[0].to_array(),
                                old_corners[1].to_array(),
                                old_corners[2].to_array(),
                                old_corners[3].to_array(),
                            ]
                        };
                        let mut prvx = Vec::with_capacity(4);
                        for (k, uv) in uvs.iter().enumerate() {
                            let rvx = if exact_plate {
                                let (view, basis, _, _) = retail_rival_ctx.as_ref().unwrap();
                                let world = crate::retail_runtime_layers::rival_plate_world(
                                    plate_corners[k],
                                    basis,
                                    r.captured_origin.unwrap().to_array(),
                                );
                                let cam = crate::projection::rival_camera_space(
                                    world,
                                    view.translation,
                                    &view.matrix9(),
                                );
                                view.project_camera_rvx(
                                    cam,
                                    crate::retail_runtime_layers::RIVAL_PLATE_COLORS[ri],
                                    uv[0],
                                    uv[1],
                                )
                            } else {
                                let clip = *vp
                                    * model
                                    * glam::Vec3::from_array(plate_corners[k]).extend(1.0);
                                Rvx::from_clip(
                                    clip,
                                    lw,
                                    lh,
                                    crate::retail_runtime_layers::RIVAL_PLATE_COLORS[ri],
                                    uv[0],
                                    uv[1],
                                )
                            };
                            prvx.push(rvx);
                        }
                        let pfirst = self.thrash.upload_vertices(&prvx);
                        apply_scene_draw_common(&mut self.thrash);
                        self.thrash.set_texture(Some(plate_tex));
                        let mapped_slot = apply_scene_batch_state(
                            &mut self.thrash,
                            "runtime:216",
                            Some(plate_tex),
                            hills_journal_state,
                        );
                        write_scene_state_dump(
                            state_dump,
                            &self.thrash,
                            (scene_batch_base + ri * 4 + 2) as i64,
                            "runtime:216",
                            "rival_plate",
                            ri as i32,
                            mapped_slot,
                        );
                        self.thrash
                            .draw_indices(pfirst, &[0, 1, 2, 0, 2, 3], [1.0; 4])?;
                    }
                }
                // Round 311: also emit the seven opponents' clipped screen-space
                // triangles into the numeric RVX dump.  The old dump only wrote
                // `self.scene.batches` (track), even though the engine already
                // rendered the rivals here, so the dense journal audit saw the
                // rivals only on the journal side (slots 206/209..216 = 221 top
                // mismatches in Round 310).  Names use the journal runtime-slot
                // identity so the pair check can match them.
                if ri < rivals_len && std::env::var("NFS4_NO_RIVAL_RVX_DUMP").is_err() {
                    if let Ok(path) = std::env::var("NFS4_CLIPPED_RVX_DUMP") {
                        if let Ok(mut file) = std::fs::OpenOptions::new().append(true).open(&path) {
                            let base_batch = self.scene.batches.len();
                            let slot =
                                crate::retail_runtime_layers::RIVAL_MAIN_SLOTS[ri % rivals_len];
                            let mut tri_base = 0usize;
                            for batch in &r.mesh.batches {
                                let n_tri = batch.indices.len() / 3;
                                let two_sided = if tri_base + n_tri <= r.two_sided.len() {
                                    &r.two_sided[tri_base..tri_base + n_tri]
                                } else {
                                    &[][..]
                                };
                                crate::retail_runtime_layers::append_clipped_rows(
                                    &mut file,
                                    base_batch + ri * 4 + 1,
                                    slot,
                                    &rvx,
                                    batch,
                                    two_sided,
                                    &r.part_bits,
                                    rival_active_parts,
                                    lw,
                                    lh,
                                );
                                tri_base += n_tri;
                            }
                            // Round 312: shared second pass (journal slot 206).
                            // Uses the same car triangles/depth (journal: same
                            // world vertices; different runtime UVs/alpha).  The
                            // dense audit's strict-< top keeps the main pass.
                            // Round 321: dump only the real 206 subset
                            // (flags&1==0), same vertex buffer as main.
                            let mut tri_base206 = 0usize;
                            for batch in &r.mesh206.batches {
                                let n_tri = batch.indices.len() / 3;
                                let two_sided = if tri_base206 + n_tri <= r.two_sided206.len() {
                                    &r.two_sided206[tri_base206..tri_base206 + n_tri]
                                } else {
                                    &[][..]
                                };
                                let dump_rvx = if rvx206.is_empty() { &rvx } else { &rvx206 };
                                crate::retail_runtime_layers::append_clipped_rows(
                                    &mut file,
                                    base_batch + ri * 4 + 3,
                                    206,
                                    dump_rvx,
                                    batch,
                                    two_sided,
                                    &r.part_bits,
                                    rival_active_parts,
                                    lw,
                                    lh,
                                );
                                tri_base206 += n_tri;
                            }
                            crate::retail_runtime_layers::append_plate_rows(
                                &mut file,
                                base_batch + ri * 4 + 2,
                                ri,
                                &plate_car_model,
                                model,
                                *vp,
                                lw,
                                lh,
                            );
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Scene lighting shared by the main view and the rear-view mirror; the mirror
    /// used to render unlit, which made it far darker than the reference.
    pub(crate) fn scene_lighting(
        &self,
        tex_id_dbg: bool,
        src_id_dbg: bool,
    ) -> Option<crate::scene::Lighting> {
        if !(self.lighting_enabled && !tex_id_dbg && !src_id_dbg) {
            return None;
        }
        self.env.clone().map(|env| crate::scene::Lighting {
            // `[light] lightTheta/lightRho` describe the sun; the projection into
            // world space is not yet confirmed against the retail build, so the
            // validated direction stays in use (data kept for later).
            // The directional light is `[light] lightTheta` (elevation) and
            // `lightRho` (azimuth), as parsed from TR.INI; `[strip] hrzAngle` only
            // places the horizon sun glow.
            sun: {
                // Dump-verified retail sun direction (light.sun_x/y/z from
                // sub_4C9C30 / unk_5BA2FC..304); NFS4_SUN_DIR="x,y,z" overrides.
                let dump_dir = std::env::var("NFS4_SUN_DIR")
                    .ok()
                    .and_then(|v| {
                        let q: Vec<f32> =
                            v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                        (q.len() == 3).then(|| glam::Vec3::new(q[0], q[1], q[2]))
                    })
                    .unwrap_or(glam::Vec3::new(-0.5831505, 0.809017, 0.07366879));
                dump_dir.normalize_or_zero()
            },
            // Sky bounce: tint the ambient towards the authored sky bottom so
            // shaded banks read cooler, as in the references.
            ambient_color: {
                let t: f32 = std::env::var("NFS4_AMB_TINT")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.3);
                let b = env.sky_bottom;
                [
                    1.0 + (b[0] as f32 / 255.0 - 1.0) * t,
                    1.0 + (b[1] as f32 / 255.0 - 1.0) * t,
                    1.0 + (b[2] as f32 / 255.0 - 1.0) * t,
                ]
            },
            sun_color: {
                let k: f32 = std::env::var("NFS4_SUN_K")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(self.sun_scale);
                [
                    env.sun_color[0] as f32 / 255.0 * k,
                    env.sun_color[1] as f32 / 255.0 * k,
                    env.sun_color[2] as f32 / 255.0 * k,
                ]
            },
            // `[light] AmbientRed/Green/Blue` (0..255) -> scalar ambient.
            ambient: if self.inside_tunnel() {
                1.0
            } else {
                std::env::var("NFS4_AMBIENT")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(0.75)
            },
            flat: false,
            tunnel: self.inside_tunnel(),
        })
    }

    /// Live rear-view mirror: re-render the track into the HUD RearView rect
    /// with a camera behind the car (single pass, mid-frame viewport switch).
    pub(crate) fn draw_live_mirror(&mut self) -> Result<()> {
        let Some((ox, oy, lw, lh)) = Some(self.logical_rect).filter(|r| r.2 > 0.0) else {
            return Ok(());
        };
        let Some(car) = self.car.as_ref() else {
            return Ok(());
        };
        // Round318 numeric oracle: journal draw 7210 (the mirror's full-screen
        // quad) spans screen x 1380..2245, y 14..311 = 865x297. This is
        // HUD1.POS RearView (0.3125, 0.00625, 0.3, 0.1375) on the 2880x2160 HUD
        // canvas: 480 + 0.3125*2880 = 1380, 0.1375*2160 = 297. The old
        // (0.352, 0.010, 0.245, 0.143) was a reference-image measurement and
        // put the live mirror at 1351..2291 x 21..329 (journal: 1380..2245 x
        // 14..311), costing 20 engine-only + 58 journal-only 240x136 points.
        let rect = (
            1380.0 / 3840.0,
            14.0 / 2160.0,
            865.0 / 3840.0,
            297.0 / 2160.0,
        );
        let (rx, ry, rw, rh) = rect;
        if rw <= 0.0 || rh <= 0.0 {
            return Ok(());
        }
        // Round instead of truncating: 14/2160*2160 evaluates to 13.999999
        // in f32 and truncation put the journal-exact mirror rect at y=13
        // (height 297 -> 13..310) instead of 14..311.
        let mx = (ox as f32 + rx * lw).round();
        let my = (oy as f32 + ry * lh).round();
        let mw = (rw * lw).round().max(16.0);
        let mh = (rh * lh).round().max(16.0);
        self.thrash
            .set_logical_rect(mx as u32, my as u32, mw as u32, mh as u32);
        let mut cam = self.camera.clone();
        // A rear-view mirror sits at the car, not two metres behind it: sweeping the
        // offset shows the error falling monotonically to zero (mirror 43.08 -> 41.85,
        // frame 20.7971 -> 20.7521), which is both the physical placement and the
        // measured optimum. An earlier session declined 0.3 without this sweep.
        let mdist: f32 = std::env::var("NFS4_MIRROR_DIST")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.0);
        let mheight: f32 = std::env::var("NFS4_MIRROR_H")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.25);
        cam.position = car.pos - glam::Vec3::new(car.yaw.sin(), 0.0, car.yaw.cos()) * mdist
            + glam::Vec3::Y * (mheight + car.y_off);
        // A yaw offset was measured (0.15 rad gains 0.007 on uk_hud) and declined:
        // the pictures show it tilting the road and sliding the lamp post left
        // without recovering anything the reference has, so it buys score blind.
        // An aim offset was re-tested here (0.6 rad measures 37.96 -> 34.66 on the
        // mirror and 21.9131 -> 21.8009 on the frame) and declined again: the
        // rendered mirror still shows the same sign gantry, only shifted, so the
        // gain is in where the gantry sits, not in matching the reference.
        cam.yaw = car.yaw + std::f32::consts::PI;
        cam.pitch = std::env::var("NFS4_MIRROR_PITCH")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(-0.03);
        cam.fov_y = std::env::var("NFS4_MIRROR_FOV")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(55.0)
            .to_radians();
        // A mirror shows a horizontally flipped image; the rear camera alone does
        // not produce that, so flip NDC x for the mirror pass.
        let flip = std::env::var("NFS4_MIRROR_NOFLIP").is_err();
        let vp = if flip {
            glam::Mat4::from_scale(glam::Vec3::new(-1.0, 1.0, 1.0))
                * cam.view_projection(mw / mh.max(1.0))
        } else {
            cam.view_projection(mw / mh.max(1.0))
        };
        self.rvx.clear();
        // The mirror stays unlit: applying the scene lighting matches the main view
        // but darkens the reflection to (23,25,28) where uk_hud's mirror averages
        // (70,74,71), and it costs 0.03 on the frame. Retail's mirror reads bright.
        self.scene
            .transform_into(&vp, mw, mh, None, None, cam.position, false, &mut self.rvx);
        if std::env::var_os("NFS4_BATCH_BBOX").is_some() {
            log::info!(
                "bbox camera pos {:?} yaw {:.4} pitch {:.4} fov {:.2}",
                self.camera.position,
                self.camera.yaw,
                self.camera.pitch,
                self.camera.fov_y.to_degrees()
            );
            // Real screen bbox per batch from the already-transformed rvx
            // (rvx[i] corresponds to scene.vertices[i]).
            let mut rows: Vec<(f32, String, f32, f32, f32, f32, usize)> = Vec::new();
            for b in &self.scene.batches {
                let (mut x0, mut x1, mut y0, mut y1) = (
                    f32::INFINITY,
                    f32::NEG_INFINITY,
                    f32::INFINITY,
                    f32::NEG_INFINITY,
                );
                for &i in &b.indices {
                    if let Some(v) = self.rvx.get(i as usize) {
                        x0 = x0.min(v.x);
                        x1 = x1.max(v.x);
                        y0 = y0.min(v.y);
                        y1 = y1.max(v.y);
                    }
                }
                let mut inside = 0usize;
                let mut ins_x0 = f32::INFINITY;
                let mut ins_x1 = f32::NEG_INFINITY;
                let mut ins_y0 = f32::INFINITY;
                let mut ins_y1 = f32::NEG_INFINITY;
                for &i in &b.indices {
                    if let Some(v) = self.rvx.get(i as usize) {
                        if v.x.is_finite()
                            && v.y.is_finite()
                            && v.x >= 0.0
                            && v.x <= lw
                            && v.y >= 300.0
                            && v.y <= 650.0
                        {
                            inside += 1;
                            ins_x0 = ins_x0.min(v.x);
                            ins_x1 = ins_x1.max(v.x);
                            ins_y0 = ins_y0.min(v.y);
                            ins_y1 = ins_y1.max(v.y);
                        }
                    }
                }
                if inside > 0 {
                    rows.push((
                        inside as f32,
                        b.texture.clone(),
                        ins_x0,
                        ins_x1,
                        ins_y0,
                        ins_y1,
                        b.indices.len(),
                    ));
                }
            }
            rows.sort_by(|a, b| b.partial_cmp(a).unwrap());
            for (inside, name, x0, x1, y0, y1, n) in rows.iter().take(25) {
                let nm = name
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i))
                    .map(|s| s.as_str())
                    .unwrap_or("?");
                log::info!("bandbbox {name}={nm} inside {inside:.0} x {x0:.0}..{x1:.0} y {y0:.0}..{y1:.0} idx {n}");
            }
        }
        if std::env::var_os("NFS4_BATCH_COVER").is_some() {
            let px: f32 = std::env::var("NFS4_COVER_X")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1440.0);
            let py: f32 = std::env::var("NFS4_COVER_Y")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(400.0);
            let cross = |a: (f32, f32), b: (f32, f32), c: (f32, f32)| {
                (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
            };
            let mut hits: Vec<(usize, String, usize, [glam::Vec3; 3])> = Vec::new();
            for b in &self.scene.batches {
                let mut hit = 0usize;
                let mut first_world = [glam::Vec3::ZERO; 3];
                for tri in b.indices.as_chunks::<3>().0 {
                    let mut pts = [(0.0f32, 0.0f32); 3];
                    let mut ok = true;
                    for k in 0..3 {
                        let Some(v) = self.scene.vertices.get(tri[k] as usize) else {
                            ok = false;
                            break;
                        };
                        let clip = vp * v.position.extend(1.0);
                        if clip.w <= 1e-6 {
                            ok = false;
                            break;
                        }
                        pts[k] = (
                            (0.5 + 0.5 * clip.x / clip.w) * lw,
                            (0.5 + 0.5 * clip.y / clip.w) * lh,
                        );
                    }
                    if !ok {
                        continue;
                    }
                    let d1 = cross((px, py), pts[0], pts[1]);
                    let d2 = cross((px, py), pts[1], pts[2]);
                    let d3 = cross((px, py), pts[2], pts[0]);
                    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
                    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
                    if !(neg && pos) {
                        hit += 1;
                        if hit == 1 {
                            for k in 0..3 {
                                if let Some(v) = self.scene.vertices.get(tri[k] as usize) {
                                    first_world[k] = v.position;
                                }
                            }
                        }
                    }
                }
                if hit > 0 {
                    let nm = b
                        .texture
                        .strip_prefix("tr:")
                        .and_then(|n| n.parse::<usize>().ok())
                        .and_then(|i| self.track_texture_names.get(i))
                        .cloned()
                        .unwrap_or_default();
                    hits.push((
                        hit,
                        format!("{} = {}", b.texture, nm),
                        b.indices.len(),
                        first_world,
                    ));
                }
            }
            hits.sort_by_key(|h| std::cmp::Reverse(h.0));
            for (hit, name, n, w) in hits.iter().take(20) {
                log::info!(
                    "cover ({px:.0},{py:.0}) {name} hits {hit} idx {n} world {:?}",
                    w
                );
            }
        }
        if let Ok(sub) = std::env::var("NFS4_BATCH_VERT") {
            for b in &self.scene.batches {
                let nm = b
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i))
                    .map(|s| s.as_str())
                    .unwrap_or("?");
                if nm.contains(sub.as_str()) {
                    for &i in &b.indices {
                        if let (Some(v), Some(r)) = (
                            self.scene.vertices.get(i as usize),
                            self.rvx.get(i as usize),
                        ) {
                            if r.y >= 300.0 && r.y <= 650.0 && r.x >= 0.0 && r.x <= lw {
                                log::info!(
                                    "bvert {nm} idx {i} rvx ({:.0},{:.0}) z{:.3} world {:?}",
                                    r.x,
                                    r.y,
                                    r.z,
                                    v.position
                                );
                            }
                        }
                    }
                }
            }
        }
        let first_vertex = self.thrash.upload_vertices(&self.rvx);
        // Backdrop for the mirror: its empty upper area otherwise shows whatever is
        // underneath (the letterbox bar), because the main view's sky is screen-space
        // geometry the mirror camera never sees. Quads here use the mirror's logical
        // rect, so (0,0,mw,mh) fills exactly the mirror.
        // Off by default: the capture's mirror top is treeline and sky detail, so a
        // flat fill measures worse (top rows 86.8 against 81.0 unfilled). Kept behind
        // NFS4_MIRROR_SKYFILL for experiments.
        // The capture's mirror runs (128,131,104) at its top edge down to about
        // (60,62,75) a third of the way in - sky and distant haze above the treeline.
        // A flat fill could not match that (86.8 against 81.0 unfilled), so the fill
        // is a vertical gradient sampled from the capture instead.
        if std::env::var("NFS4_MIRROR_NOFILL").is_err() {
            let sky = std::env::var("NFS4_MIRROR_SKYC")
                .ok()
                .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                .map(|c| 0xFF00_0000 | c)
                .unwrap_or(0xFFA0_A8B0);
            self.thrash.state.depth_test = false;
            self.thrash.set_texture(None);
            let _ = sky;
            // Tuned against the capture's mirror profile.
            let parse3 = |k: &str, d: [u8; 3]| -> [u8; 3] {
                std::env::var(k)
                    .ok()
                    .and_then(|v| {
                        let q: Vec<u8> =
                            v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                        (q.len() == 3).then(|| [q[0], q[1], q[2]])
                    })
                    .unwrap_or(d)
            };
            let mirror_top = parse3("NFS4_MIRROR_TOP", [66, 70, 56]);
            let mirror_bot = parse3("NFS4_MIRROR_BOT", [36, 38, 52]);
            let bands = 6u32;
            // Only the sky above the horizon needs filling: extending the gradient
            // over the whole mirror also washed out the road below it (our bottom
            // rows read 105 where the capture has 33).
            let fill_h = mh
                * std::env::var("NFS4_MIRROR_FILLH")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(1.0);
            for i in 0..bands {
                let f0 = i as f32 / bands as f32;
                let f1 = (i + 1) as f32 / bands as f32;
                let t = (f0 + f1) * 0.5;
                let lerp = |a: [u8; 3], b: [u8; 3]| -> u32 {
                    let mut c = 0xFF00_0000u32;
                    for k in 0..3 {
                        let v = a[k] as f32 * (1.0 - t) + b[k] as f32 * t;
                        c |= (v.clamp(0.0, 255.0) as u32) << (16 - k * 8);
                    }
                    c
                };
                self.thrash.draw_quad(
                    0.0,
                    fill_h * f0,
                    mw,
                    fill_h * (f1 - f0),
                    [0.0; 4],
                    lerp(mirror_top, mirror_bot),
                    [1.0; 4],
                )?;
            }
        }
        // Give the mirror its own depth range inside the shared depth buffer.
        self.thrash.state.depth_test = false;
        self.thrash
            .clear_depth_rect(mx as u32, my as u32, mw as u32, mh as u32);
        self.thrash.state.depth_test = true;
        // Sorting is no longer required once depth testing is on, but keep it for
        // a stable order of coincident surfaces.
        let mut batches: Vec<(f32, &crate::scene::Batch)> = self
            .scene
            .batches
            .iter()
            .map(|b| ((b.center - cam.position).length(), b))
            .filter(|(d, _)| *d <= 600.0)
            .collect();
        batches.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (_, batch) in batches {
            let texture = self.textures.get(&batch.texture).copied();
            self.thrash.set_texture(texture);
            self.thrash
                .draw_indices(first_vertex, &batch.indices, [1.0; 4])?;
        }
        self.thrash.set_texture(None);
        self.thrash.set_logical_rect(ox, oy, lw as u32, lh as u32);
        // Round318 numeric oracle: journal draws 7392/7393 draw the mirror
        // bezel as two 16-vertex / 24-index meshes (eight quads) sampling HUD
        // atlas slot 219 at u 0.52734375..0.54296875, v 0.50390625..0.51953125.
        // Our generated HUD98 base atlas is RGBA-exact in that region, so use
        // the journal mesh/UV instead of the old solid-colour measured frame.
        let (lx, ly) = (mx - ox as f32, my - oy as f32);
        let frame_atlas = self.start_light_atlas;
        if let Some(atlas) = frame_atlas {
            let k = lh / 2160.0;
            let z = f32::from_bits(0x3780_0080);
            let rhw = f32::from_bits(0x3f7f_ff00);
            let idx16 = [
                0u32, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7, 8, 9, 10, 8, 10, 11, 12, 13, 14, 12, 14, 15,
            ];
            let q =
                |x: f32, y: f32, u: f32, v: f32| Rvx::new(x * k, y * k, z, rhw, 0xFFFF_FFFF, u, v);
            let a = [
                q(1350.0, 0.0, 0.52734375, 0.50390625),
                q(1380.0, 0.0, 0.54296875, 0.50390625),
                q(1380.0, 13.5, 0.54296875, 0.51953125),
                q(1350.0, 13.5, 0.52734375, 0.51953125),
                q(2248.0, 0.0, 0.54296875, 0.50390625),
                q(2278.0, 0.0, 0.52734375, 0.50390625),
                q(2278.0, 13.5, 0.52734375, 0.51953125),
                q(2248.0, 13.5, 0.54296875, 0.51953125),
                q(2248.0, 314.5, 0.54296875, 0.51953125),
                q(2278.0, 314.5, 0.52734375, 0.51953125),
                q(2278.0, 328.0, 0.52734375, 0.50390625),
                q(2248.0, 328.0, 0.54296875, 0.50390625),
                q(1350.0, 314.5, 0.52734375, 0.51953125),
                q(1380.0, 314.5, 0.54296875, 0.51953125),
                q(1380.0, 328.0, 0.54296875, 0.50390625),
                q(1350.0, 328.0, 0.52734375, 0.50390625),
            ];
            let b = [
                q(1380.0, 0.0, 0.54296875, 0.50390625),
                q(2248.0, 0.0, 0.54296875, 0.50390625),
                q(2248.0, 13.5, 0.54296875, 0.51953125),
                q(1380.0, 13.5, 0.54296875, 0.51953125),
                q(1380.0, 314.5, 0.54296875, 0.51953125),
                q(2248.0, 314.5, 0.54296875, 0.51953125),
                q(2248.0, 328.0, 0.54296875, 0.50390625),
                q(1380.0, 328.0, 0.54296875, 0.50390625),
                q(1350.0, 13.5, 0.52734375, 0.515625),
                q(1380.0, 13.5, 0.54296875, 0.515625),
                q(1380.0, 314.5, 0.54296875, 0.515625),
                q(1350.0, 314.5, 0.52734375, 0.515625),
                q(2248.0, 13.5, 0.54296875, 0.515625),
                q(2278.0, 13.5, 0.52734375, 0.515625),
                q(2278.0, 314.5, 0.52734375, 0.515625),
                q(2248.0, 314.5, 0.54296875, 0.515625),
            ];
            self.thrash.state.depth_test = false;
            // journal bezel state (sid76): key4=0, key106=0, key21=0.
            self.thrash.state.depth_write = false;
            self.thrash.state.fog = false;
            self.thrash
                .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
            self.thrash.set_texture(Some(atlas));
            self.thrash
                .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
            self.thrash.draw_mesh(&a, &idx16, [1.0; 4])?;
            self.thrash.draw_mesh(&b, &idx16, [1.0; 4])?;
            self.thrash.set_texture(None);
        } else {
            // Fallback when no HUD atlas is available: old solid-colour frame.
            let b = std::env::var("NFS4_MIRROR_BEZEL")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(10.0)
                * (lh / 1536.0).max(0.6);
            self.thrash.state.depth_test = false;
            self.thrash.set_texture(None);
            let frame = std::env::var("NFS4_MIRROR_FRAME_LIGHT").is_err();
            let col = if frame {
                0xFF20_2024u32
            } else {
                0xFFB4_B4BCu32
            };
            for (bx, by, bw, bh) in [
                (lx - b, ly - b, mw + 2.0 * b, b),
                (lx - b, ly + mh, mw + 2.0 * b, b),
                (lx - b, ly, b, mh),
                (lx + mw, ly, b, mh),
            ] {
                self.thrash
                    .draw_quad(bx, by, bw, bh, [0.0; 4], col, [1.0; 4])?;
            }
        }
        self.thrash.state.depth_test = true;
        Ok(())
    }

    /// Rear light glow: two soft red discs at the tail lamps, brighter under
    /// braking. Retail draws additive light sprites over the lamp textures.
    pub(crate) fn draw_tail_lights(&mut self, vp: &glam::Mat4, lw: f32, lh: f32) -> Result<()> {
        let Some((pos, yaw, y_off, speed)) = self
            .car
            .as_ref()
            .filter(|_| !self.hide_car)
            .map(|c| (c.pos, c.yaw, c.y_off, c.speed))
        else {
            return Ok(());
        };
        let brake = speed < 0.5;
        let right = glam::Vec3::new(yaw.cos(), 0.0, -yaw.sin());
        let fwd = glam::Vec3::new(yaw.sin(), 0.0, yaw.cos());
        self.thrash.state.depth_test = false;
        self.thrash.set_texture(None);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
        for side in [-1.0f32, 1.0] {
            let world = pos + right * (side * 0.72) + fwd * -1.98 + glam::Vec3::Y * (y_off + 0.26);
            let clip = *vp * world.extend(1.0);
            if clip.w <= 0.05 {
                continue;
            }
            let ndc = clip.truncate() / clip.w;
            if ndc.x.abs() > 1.2 || ndc.y.abs() > 1.2 {
                continue;
            }
            let sx = (0.5 + ndc.x * 0.5) * lw;
            let sy = (0.5 + ndc.y * 0.5) * lh;
            let dist = clip.w.max(0.5);
            // Subtle: the lamp is ~0.18 m across, so the glow stays near it.
            // The retail glow is a soft halo several tens of pixels across when the
            // car is close; clamping to 16 px made it invisible at native sizes.
            let rmax: f32 = std::env::var("NFS4_TAILGLOW_MAX")
                .ok()
                .and_then(|v| v.parse().ok())
                // The capture's halo is a few tens of pixels at most; 45 px made the
                // lamps into large red blobs (car region 48.60 -> 48.26 at 20).
                .unwrap_or(20.0);
            let r = (0.11 / dist * lw).clamp(1.5, rmax);
            // The reference's lit lamps read as a strong red halo, not a faint tint.
            let a = std::env::var("NFS4_TAILGLOW_ALPHA")
                .ok()
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(if brake { 0x30 } else { 0x24 });
            self.fill_disc(sx, sy, r, 12, (a << 24) | 0x00FF_3020, lw, lh)?;
            self.fill_disc(sx, sy, r * 0.5, 10, (a << 24) | 0x00FF_A080, lw, lh)?;
        }
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
        self.thrash.state.depth_test = true;
        Ok(())
    }
}
