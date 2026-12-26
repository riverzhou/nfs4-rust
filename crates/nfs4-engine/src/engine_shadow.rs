use super::*;

impl Engine {
    /// Round 309: the slot-11 dark shadow strips of the two nearest opponents
    /// are full half-road quads around their VRoad road node (journal: nodes
    /// 1068 and 1071 -> 3 quads each on the side of their lane).  Called after
    /// `spawn_car_at_start` has populated `self.rivals`; rebuilds by removing
    /// the old batch first.
    pub(crate) fn install_retail_shadows(&mut self) {
        self.scene
            .batches
            .retain(|b| b.texture != retail_markings::SHADOW_TEXTURE);
        // Round733: the tick640 same-run RDC VB has no slot-11 scene-layer
        // rows: all 57 `0x6fffffff` rows are the 7 rival-replay shadow quads
        // (6 rows each) + the 15-row own-car shadow.  Those 7 replay shadow
        // draws already carry the geometry, so installing the computed layer
        // would duplicate it (skip: B 1801 -> 1227 diff px).
        if rival_r725_replay_tick().is_some() {
            return;
        }
        let Some(sp) = self.spline.clone() else {
            return;
        };
        let mut nodes = Vec::new();
        let mut lanes = Vec::new();
        let mut vehicle_frames: Vec<([f32; 3], [f32; 3], [f32; 3], [f32; 3])> = Vec::new();
        for r in self.rivals.iter().take(7) {
            let mut best = 0usize;
            let mut best_d = f32::MAX;
            for (i, a) in sp.arc.iter().enumerate() {
                let d = (a - r.s).abs();
                if d < best_d {
                    best_d = d;
                    best = i;
                }
            }
            nodes.push(best);
            lanes.push(r.lane);
            let (centre, right, up, forward) =
                if let (Some(c), Some(m)) = (r.debug_centre.or(r.captured_origin), r.debug_model) {
                    (
                        c.to_array(),
                        m.x_axis.truncate().to_array(),
                        m.y_axis.truncate().to_array(),
                        m.z_axis.truncate().to_array(),
                    )
                } else {
                    let (p, right, _f) = sp.sample(r.s);
                    let centre = p + right * r.lane;
                    let fwd = glam::Vec3::new(r.yaw.sin(), 0.0, -r.yaw.cos());
                    (
                        centre.to_array(),
                        [fwd.z, 0.0, -fwd.x],
                        [0.0, 1.0, 0.0],
                        fwd.to_array(),
                    )
                };
            vehicle_frames.push((centre, right, up, forward));
        }
        if nodes.is_empty() {
            return;
        }
        // build_shadow_strips only needs the ref points for its row geometry.
        let vr: Vec<nfs4_assets::frd::VRoad> = sp
            .pts
            .iter()
            .map(|(p, _, _)| nfs4_assets::frd::VRoad {
                ref_pt: p.to_array(),
                ..Default::default()
            })
            .collect();
        // Round733: tick451 oracle has exactly one half-road strip (18 rows,
        // tiled uv) + six car-shadow quads (6 rows each, uv 0..1).  The
        // nearest opponent gets the road strip; every other opponent (1..=6)
        // gets the racer-box quad.  The old 2-strip / 5-quad split drew a
        // rival-1 strip retail does not have (A diff 168 -> 1 px).
        let mut layer = retail_markings::build_shadow_strips(&vr, &nodes[..1], &lanes[..1]);
        // Round 670: the two HILLS half-road strips are the raw FRD chunk-4
        // tex147 road quads (the same 160-quad ZR01 surface that Round 659
        // restored) lifted +0.075 in WORLD Y.  The former reconstructed
        // `row_center` / `row_right` vertices differ by up to 0.34 mm (and
        // 1-5 rhw ULPs).  Use the FRD f32 vertex bits directly: the vertex
        // bases live in the same scene vertex array as `static_frd_quad_debug`.
        // The UV is a racer-anchored planar mapping:
        //   u = 0.5 + dot(p - racer_pos, right_xz_unit) / tile_u
        //   v = 0.5 + dot(p - racer_pos, perp(right_xz_unit)) / tile_v
        // with the tile lengths fitted from the tick451 v4 buffer.
        if crate::retail_road::is_hills_pairfinal_vroad(&vr)
            && nodes.len() >= 2
            && nodes[0] == 1068
            && layer.vertices.len() == 12
        {
            let mut road: Vec<[f32; 3]> = Vec::new();
            for q in &self.static_frd_quad_debug {
                if q.chunk == 4 {
                    for i in q.vertex_base..q.vertex_base + 4 {
                        if let Some(v) = self.scene.vertices.get(i as usize) {
                            road.push(v.position.to_array());
                        }
                    }
                }
            }
            if !road.is_empty() {
                for v in layer.vertices.iter_mut() {
                    let mut best = None;
                    let mut best_d = f32::MAX;
                    for q in &road {
                        // The strip is the road vertex lifted +0.075 in y;
                        // match in xz (the procedural row vertex is within
                        // 0.34 mm of the FRD vertex, the lift is 75 mm).
                        let dx = q[0] - v.position[0];
                        let dz = q[2] - v.position[2];
                        let d = dx * dx + dz * dz;
                        if d < best_d && d < 0.01 * 0.01 {
                            best_d = d;
                            best = Some(*q);
                        }
                    }
                    if let Some(q) = best {
                        v.position = [q[0], q[1] + 0.075, q[2]];
                    }
                }
                for (vi, v) in layer.vertices.iter_mut().enumerate() {
                    let k = vi / 12;
                    let (origin, right, up, forward) = vehicle_frames[k];
                    // Round 709: use the retail slot-11 UV chain (sub_509BE0 ->
                    // sub_509AB0 frame -> sub_5092F0 scaled-row dot -> (x+1)*0.5)
                    // instead of Round672's algebraically-equivalent fitted
                    // expression; its f32 rounding order matches the oracle
                    // bit-for-bit (36/36 tick451 strip vertices).
                    let shadow_box = self.rivals[k].shadow_box;
                    v.uv = retail_markings::shadow_strip_uv_retail(
                        v.position,
                        origin,
                        right,
                        up,
                        forward,
                        shadow_box[0],
                        shadow_box[2],
                    );
                }
            }
        }
        // Round 663: the remaining five opponents' slot-11 draws are not road
        // rows — they are per-model rectangles in the racer's own basis, sized
        // by the FCE header shadow box (+0x4c/+0x50/+0x54), centred on the
        // racer origin (tick451 v4 back-projection).  The captured overlay
        // provides that exact origin and basis; otherwise fall back to the
        // spline sample at the rival's arc + lane.
        let mut cars = Vec::new();
        for (i, r) in self.rivals.iter().skip(1).enumerate() {
            let (centre, right, up, forward) = vehicle_frames[i + 1];
            // Round 671: sub_5099C0 -> sub_54BB90 (M at +0x34, pos at +8)
            // -> sub_4E9A50 (M1 at +0xA4, P at +0xC8) -> world Y +0.075.
            // Outside the captured overlay there is no ground frame: reuse the
            // racer basis and put P one box height below the origin so the
            // general formula collapses to the old centred rectangle.
            let (ground_matrix, ground_origin) = r.captured_shadow_ground.unwrap_or_else(|| {
                (
                    [
                        right[0], right[1], right[2], up[0], up[1], up[2], forward[0], forward[1],
                        forward[2],
                    ],
                    [
                        centre[0] - up[0] * r.shadow_box[1],
                        centre[1] - up[1] * r.shadow_box[1],
                        centre[2] - up[2] * r.shadow_box[1],
                    ],
                )
            });
            cars.push(retail_markings::ShadowCarQuad {
                centre,
                right,
                up,
                forward,
                half_width: r.shadow_box[0],
                height: r.shadow_box[1],
                half_length: r.shadow_box[2],
                ground_matrix,
                ground_origin,
            });
        }
        let extra = retail_markings::build_shadow_car_quads(&cars);
        let extra_base = layer.vertices.len() as u32;
        layer.vertices.extend(extra.vertices);
        layer
            .indices
            .extend(extra.indices.iter().map(|i| i + extra_base));
        log::info!(
            "retail shadow strips: +{} verts (nodes {:?}) +{} car-shadow verts",
            extra_base,
            nodes,
            layer.vertices.len() - extra_base as usize
        );
        let shadow_base = self.scene.vertices.len();
        add_marking_layer(&mut self.scene, &layer, retail_markings::SHADOW_TEXTURE);
        // Round 671: only the five FCE shadow-box quads go through
        // sub_509BE0's staged view transform; the 24 strip vertices above use
        // the generic sub_454100 camera_space path (already raw exact).
        for v in self.scene.vertices[shadow_base + extra_base as usize..].iter_mut() {
            v.retail_shadow_view = true;
        }
    }

    pub fn set_camera_pose(&mut self, position: glam::Vec3, yaw: f32, pitch: f32, fov_deg: f32) {
        self.camera.clear_exact_basis();
        self.camera.position = position;
        self.camera.yaw = yaw;
        self.camera.pitch = pitch;
        self.camera.fov_y = fov_deg.to_radians();
    }

    /// Optional memory-verified retail camera basis (right/up/forward, raw
    /// f32) for the pose installed by [`Engine::set_camera_pose`]. The dumped
    /// `CameraPose` basis is not orthonormal (gstate frame1435:
    /// up·forward=-3.82e-5, norms 0.999909..0.999960), so NFS4's
    /// `sub_453FB0` projection uses these vectors directly instead of
    /// reconstructing them from yaw/pitch. Normal camera look/move/pose
    /// updates automatically return to the yaw/pitch camera.
    pub fn set_camera_exact_basis(
        &mut self,
        right: glam::Vec3,
        up: glam::Vec3,
        forward: glam::Vec3,
    ) {
        self.camera.set_exact_basis(right, up, forward);
    }

    /// Place the player's car a fixed distance in front of the (static) camera,
    /// independent of `start_s`. `start_s` also selects the fog region, so using it
    /// to change the car's on-screen size drags the fog along with it.
    /// Park the camera beside the player car for mesh/shading inspection.
    pub fn car_side_view(&mut self, dist: f32) {
        let (Some(sp), Some(car)) = (self.spline.clone(), self.car.as_ref()) else {
            return;
        };
        let idx = sp.nearest_index(car.pos);
        let (_p, right, _f) = sp.sample(sp.arc[idx]);
        self.camera.position = car.pos + right * dist + glam::Vec3::Y * 1.4;
        let d = (car.pos - self.camera.position).normalize_or_zero();
        self.camera.yaw = d.x.atan2(-d.z);
        self.camera.pitch = -0.08;
    }

    pub fn set_car_dist(&mut self, dist: f32) {
        self.car_dist = dist;
    }

    pub fn set_car_dy(&mut self, dy: f32) {
        self.car_dy = dy;
    }

    /// Debug-only captured-state translation overlay. Positions are the already
    /// captured rendered centres (including y suspension). Rotations stay the
    /// existing measured countdown rotations: translation-only approximation.
    pub fn apply_captured_state_overlay(
        &mut self,
        racers: &[[f32; 3]],
        bases: &[[[f32; 3]; 3]],
        shadow_ground: &[([f32; 9], [f32; 3])],
    ) {
        self.captured_own_basis = bases.first().copied();
        self.captured_hud_positions = if racers.len() == 8 {
            let mut a = [(0.0f32, 0.0f32); 8];
            for (i, p) in racers.iter().enumerate() {
                a[i] = (p[0], p[2]);
            }
            Some(a)
        } else {
            None
        };
        if let (Some(car), Some(p)) = (self.car.as_mut(), racers.first()) {
            car.pos = glam::Vec3::from_array(*p);
            car.y_off = 0.0;
            car.y_vel = 0.0;
            if let Some(b) = bases.first() {
                car.yaw = b[2][0].atan2(b[2][2]);
            }
        }
        let n = self.rivals.len();
        let mut debug_proj_data: Vec<([f64; 3], [[f64; 3]; 3], [f64; 3])> = Vec::new();
        for (i, r) in self.rivals.iter_mut().enumerate().take(7) {
            if let Some(p) = racers.get(i + 1) {
                let c0 =
                    glam::Vec3::from_array(bases.get(i + 1).map(|b| b[0]).unwrap_or([1., 0., 0.]));
                let c1 =
                    glam::Vec3::from_array(bases.get(i + 1).map(|b| b[1]).unwrap_or([0., 1., 0.]));
                let c2 =
                    glam::Vec3::from_array(bases.get(i + 1).map(|b| b[2]).unwrap_or([0., 0., 1.]));
                let _ = n;
                // Round469 debug-only: old measured-model translations encode the model's local mesh pivot.
                // captured_pos is the racer centre, so mesh origin = captured_pos + M*local_pivot.
                let pivots = [
                    [0.00001f32, -0.07299, -0.20112],
                    [0.0, -0.10472, 0.00219],
                    [-0.00001, -0.05087, -0.03381],
                    [-0.00254164, -0.0597565, 0.03755708],
                    [0.0, 0.04868, -0.33962],
                    [-0.00002, 0.02817, -0.03627],
                    [-0.00003, -0.10521, -0.00538],
                ];
                // captured spawn order -> old measured model index (actual model, not old spawn slot)
                let old_model_for_spawn = [3usize, 4, 2, 1, 0, 0, 4];
                let pmode = std::env::var("NFS4_CAPTURED_PIVOT_MODE").unwrap_or_default();
                let mut mesh_origin = glam::Vec3::from_array(*p);
                let mut used_lp = [0.0f32; 3];
                let solved_pivots = [
                    [-0.00253470f32, -0.07471182, 0.03862994],
                    [0.000004, -0.10879512, -0.33180866],
                    [-0.00001673, -0.05086606, -0.03382],
                    [0.0000043, -0.03250853, -0.00624739],
                    [0.00000152, 0.02631672, -0.21270876],
                    [0.00001158, 0.02560993, -0.21305942],
                    [-0.00000010, -0.10881806, -0.33126987],
                ];
                let solved2_pivots = [
                    [-0.00253735f32, -0.07471381, 0.03862794],
                    [-0.000000199, -0.108787785, -0.331275195],
                    [-0.000012049, -0.05086562, -0.033819977],
                    [0.000003747, -0.032491746, -0.006236035],
                    [-0.000000486, 0.026322295, -0.212708401],
                    [0.000007795, 0.026338606, -0.212977616],
                    [-0.000000135, -0.108811238, -0.331269081],
                ];
                let solved3_pivots = [
                    [-0.002535760f32, -0.074714140, 0.038626280],
                    [-0.000000078, -0.108809868, -0.331274988],
                    [-0.000013618, -0.050865073, -0.033820032],
                    [0.000000128, -0.032492348, -0.006241392],
                    [-0.000000386, 0.026322278, -0.212706599],
                    [-0.000000342, 0.026334187, -0.212697474],
                    [0.000000336, -0.108809673, -0.331268560],
                ];
                if pmode == "solved3"
                    || pmode == "solved2"
                    || pmode == "solved"
                    || pmode == "all"
                    || (pmode == "p911" && i == 0)
                {
                    let lp = if pmode == "solved3" {
                        let mut ti = i % 7;
                        if let Ok(pmap) = std::env::var("NFS4_CAPTURED_PIVOT_BY_MODEL") {
                            let second = pmap == "second";
                            let model = std::env::var("NFS4_CAPTURED_RIVAL_MODELS")
                                .ok()
                                .and_then(|s| s.split(',').nth(i % 7).map(|x| x.to_string()))
                                .unwrap_or_default();
                            ti = match model.as_str() {
                                "P911" => 0,
                                "BMW5" => {
                                    if second {
                                        6
                                    } else {
                                        1
                                    }
                                }
                                "LDIA" => 2,
                                "FM50" => 3,
                                "FF50" => {
                                    if second {
                                        5
                                    } else {
                                        4
                                    }
                                }
                                _ => i % 7,
                            };
                        }
                        solved3_pivots[ti]
                    } else if pmode == "solved2" {
                        solved2_pivots[i % 7]
                    } else if pmode == "solved" {
                        solved_pivots[i % 7]
                    } else {
                        pivots[old_model_for_spawn[i % 7]]
                    };
                    used_lp = lp;
                    if std::env::var("NFS4_CAPTURED_PIVOT_F64").is_ok() {
                        let (c0a, c1a, c2a) = (c0.to_array(), c1.to_array(), c2.to_array());
                        let mut mo = [0.0f32; 3];
                        for k in 0..3 {
                            mo[k] = (p[k] as f64
                                + c0a[k] as f64 * lp[0] as f64
                                + c1a[k] as f64 * lp[1] as f64
                                + c2a[k] as f64 * lp[2] as f64)
                                as f32;
                        }
                        mesh_origin = glam::Vec3::from_array(mo);
                    } else {
                        mesh_origin += c0 * lp[0] + c1 * lp[1] + c2 * lp[2];
                    }
                }
                r.debug_model = Some(
                    glam::Mat4::from_translation(mesh_origin)
                        * glam::Mat4::from_mat3(glam::Mat3::from_cols(c0, c1, c2)),
                );
                // Round 658: retail `sub_4F0E00` takes the racer origin (a6 =
                // `racer+8`) directly, not the engine's flattened mesh pivot.
                r.captured_origin = Some(glam::Vec3::from_array(*p));
                r.debug_centre = Some(glam::Vec3::from_array(*p));
                // Round 671: racer+0xA4 / +0xC8 from the same raw_ad4 capture,
                // consumed by the sub_509BE0 -> sub_4E9A50 shadow-box path.
                r.captured_shadow_ground = shadow_ground.get(i + 1).copied();
                if std::env::var("NFS4_CAPTURED_F64_PROJ").is_ok() {
                    let m = bases
                        .get(i + 1)
                        .unwrap_or(&[[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
                    let mut mm = [[0.0f64; 3]; 3];
                    for a in 0..3 {
                        for b in 0..3 {
                            mm[a][b] = m[a][b] as f64;
                        }
                    }
                    debug_proj_data.push((
                        [p[0] as f64, p[1] as f64, p[2] as f64],
                        mm,
                        [used_lp[0] as f64, used_lp[1] as f64, used_lp[2] as f64],
                    ));
                }
            }
        }
        self.debug_captured_proj = if debug_proj_data.is_empty() {
            None
        } else {
            Some(debug_proj_data)
        };
        // Round 663: the slot-11 single-quad car shadows follow the captured
        // racer centres/bases (FCE shadow box in the racer's local frame), so
        // rebuild the shadow batch now that debug_centre/debug_model are set.
        self.install_retail_shadows();
        self.set_clock_frozen(true);
        log::warn!("DEBUG captured-state overlay applied: {} racer centres, captured raw bases ({} available)", racers.len(), bases.len());
    }

    /// Round 658: captured `racer+0x988` :OH Y rotation (turns) per racer, in
    /// the state overlay order (index 0 = player, 1.. = rivals). The retail
    /// `sub_50DD60` path feeds this into `sub_546CB0` (a4 of `sub_4F1120`).
    pub fn set_captured_rival_oh_turns(&mut self, turns: &[f32]) {
        for (i, r) in self.rivals.iter_mut().enumerate() {
            r.captured_oh_turn = turns.get(i + 1).copied();
        }
    }

    /// Round 685: captured `racer+0x98C` paint (packed ARGB) and
    /// `racer+0xA28` paint HSV V (state-overlay order: index 0 = player,
    /// 1..=7 = rivals).  When both are present, the slot-206 dark/bright
    /// vertex colour is the retail integer HSV formula of `sub_50D6F0`
    /// (`rival_206_colors`), not the legacy `NFS4_CAPTURED_PRIMARY_K` scale.
    pub fn set_captured_rival_paint(&mut self, paint: &[u32], vh: &[u32]) {
        self.captured_own_paint = paint.first().map(|p| {
            [
                ((p >> 16) & 0xFF) as u8,
                ((p >> 8) & 0xFF) as u8,
                (p & 0xFF) as u8,
            ]
        });
        let mut set = 0usize;
        for (i, r) in self.rivals.iter_mut().enumerate() {
            r.captured_paint = paint.get(i + 1).copied();
            r.captured_paint_vh = vh.get(i + 1).copied();
            if r.captured_paint.is_some() && r.captured_paint_vh.is_some() {
                set += 1;
            }
        }
        if set > 0 {
            log::info!(
                "captured rival slot-206 colours: integer HSV formula from racer+0x98C paint and +0xA28 V for {set} rivals (NFS4_CAPTURED_PRIMARY_K ignored)"
            );
        }
    }

    /// Debug-only: place the 64 Hz clock at the captured tick and stop update()
    /// before advance, so tick/countdown cannot move during debug renders.
    pub fn set_captured_sim_tick(&mut self, tick: u64, start_tick: u64) {
        self.sim_clock.set_ticks(tick);
        self.set_countdown_remaining((start_tick.saturating_sub(tick)) as f32 / 64.0);
        // Round727: a captured frame after the green light has a running race
        // clock: retail `dword_853B5C - racer+560` = tick - start_tick (64 Hz).
        // tick640 / start512 -> 128 ticks = 2.00 s, which is the gold TIME row
        // and the `HudRaceView.time_s` value.
        if tick > start_tick {
            self.race.time = (tick - start_tick) as f32 / crate::timing::RETAIL_SIM_HZ as f32;
            self.race.lap_start_tick = start_tick;
            self.captured_poststart_hud = true;
        }
        self.clock_frozen = true;
        self.captured_freeze = true;
        log::warn!(
            "DEBUG captured sim tick {} countdown {}s physics frozen{}",
            tick,
            (start_tick.saturating_sub(tick)) as f32 / 64.0,
            if tick > start_tick {
                format!(" race.time {:.2}s (tick-start)/64", self.race.time)
            } else {
                String::new()
            }
        );
    }

    /// Round727: state-built HUD gear label (`sub_4D3CF0` from racer0+0x453).
    /// `set_hud_opponent_state` keeps the journal snapshot when this is unset.
    pub fn set_hud_gear_byte(&mut self, gear_byte: u8) {
        self.hud_gear_label =
            Some(retail_hud_formula_data::retail_gear_label(gear_byte).to_string());
    }

    pub fn set_car_scale(&mut self, scale: f32) {
        self.car_scale = scale;
    }

    pub(crate) fn apply_car_dist(&mut self) {
        let d = self.car_dist;
        if d <= 0.0 {
            return;
        }
        let Some(car) = self.car.as_mut() else {
            return;
        };
        let fwd = glam::Vec3::new(self.camera.yaw.sin(), 0.0, -self.camera.yaw.cos());
        let mut pos = self.camera.position + fwd * d;
        if let Some(sp) = self.spline.as_ref() {
            // Snap to the road surface: the nearest centreline point gives y.
            pos.y = sp.nearest(pos).y + 0.05;
        }
        car.pos = pos + glam::Vec3::Y * self.car_dy;
        // The car's yaw uses `atan2(forward.x, forward.z)` (see spawn_car_at_start)
        // while the camera uses `atan2(x, -z)`, so facing the camera's forward
        // direction is `PI - camera.yaw`, not `camera.yaw`.
        car.yaw = std::f32::consts::PI - self.camera.yaw;
    }

    pub fn set_live_mirror(&mut self, on: bool) {
        self.live_mirror = on;
    }

    pub fn set_police_enabled(&mut self, on: bool) {
        self.police_enabled = on;
    }

    pub fn set_tunnel_reverb(&mut self, wet: f32) {
        self.tunnel_reverb = wet.clamp(0.0, 1.0);
    }

    pub fn set_menu_text_bias(&mut self, bias: f32) {
        self.menu_text_bias = bias;
    }

    pub fn set_menu_text_align(&mut self, align: &str) {
        self.menu_text_align = match align.to_ascii_lowercase().as_str() {
            "top" => 0,
            "bottom" => 2,
            _ => 1,
        };
    }

    pub fn set_lod_distances(&mut self, near: f32, far: f32) {
        self.lod_near = near.max(0.0);
        self.lod_far = far.max(near + 1.0);
    }

    /// Highest visual standard: draw every geometry layer at every distance.
    pub fn set_max_detail(&mut self, on: bool) {
        self.max_detail = on;
    }

    pub fn set_cull_distance(&mut self, metres: f32) {
        self.cull_distance = metres.max(0.0);
    }

    pub fn set_show_hud(&mut self, on: bool) {
        self.show_hud = on;
    }

    pub fn set_show_opponent_list(&mut self, on: bool) {
        self.show_opponent_list = on;
    }
}
