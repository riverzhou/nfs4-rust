use super::*;

impl Engine {
    pub fn new(window: &sdl3::video::Window, width: u32, height: u32) -> Result<Self> {
        // Round325: journal baseline.json msaa_config = 8 (retail live 8x
        // MSAA; vulkan.ini AntiAliasing=8).  The renderer default request is
        // 4x (MSAA_LEVEL 2), which made every HUD glyph/separator edge resolve
        // in 1/4 coverage steps instead of the journal/oracle's 1/8 steps.
        // Apply the retail baseline before the renderer/pipelines are created
        // (same call memory_replay.rs already makes).
        // Round723 debug-only AA experiment: NFS4_MSAA takes the same value as
        // vulkan.ini [Display] AntiAliasing (0/1/2/>=3 -> 1/2/4/8x).  Unset
        // keeps the retail 8x baseline exactly as before.
        let msaa_cfg = std::env::var("NFS4_MSAA")
            .ok()
            .and_then(|v| v.trim().parse::<i32>().ok())
            .unwrap_or(8);
        nfs4_gfx::set_msaa_config(msaa_cfg);
        let mut thrash = ThrashDriver::new(window, width, height)?;
        let checker = make_checker_texture(64, 64);
        let checker = thrash.alloc_texture(64, 64, &checker)?;
        let mut textures = HashMap::new();
        textures.insert("checker".to_string(), checker);

        let scene = scene::demo_scene();
        log::info!(
            "engine ready: {} vertices, {} triangles, {} batches",
            scene.vertices.len(),
            scene.triangle_count(),
            scene.batches.len()
        );

        Ok(Self {
            thrash,
            camera: Camera::default(),
            scene,
            textures,
            rvx: Vec::new(),
            show_hud: true,
            clear_color: 0xFF_10_14_20,
            track_start: None,
            pending_rect: None,
            pending_rect_top: None,
            sky: None,
            sun_scale: 1.0,
            tex_gain_map: None,
            hud_time_dx: 0.0,
            hud_16x9: false,

            hud: None,
            dial_art: std::collections::HashMap::new(),
            start_light_atlas: None,
            start_light_glow: None,
            retail_hud_font: None,
            retail_hud_atlas: None,
            retail_hud_markers: None,
            retail_hud_mirror_tex: Vec::new(),
            retail_owncar_tex_451: Vec::new(),
            retail_owncar_tex_640: Vec::new(),
            retail_rival_tex_640: Vec::new(),
            gold_state: None,
            hud_layout: "HUD1".into(),
            logical_offset: (0, 0),
            demo_speed_kmh: 0.0,
            last_car: None,
            car: None,
            spline: None,
            drive_mode: false,
            autodrive: false,
            start_s: 0.0,
            menu_lines: Vec::new(),
            menu_page: None,
            show_opponent_list: true,
            hud_speedo: true,
            hud_tach: true,
            hud_map: true,
            hud_mirror: true,
            hud_times: true,
            hud_damage: true,
            hud_cop: false,
            pending_menu_choice: None,
            config_dat: None,
            menu_background: None,
            menu_atlas: std::collections::HashMap::new(),
            engine_sound_on: true,
            widescreen: false,
            hud_canvas_width: 3840.0,
            hud_map_mode: 0,
            hud_opponent_rows: None,
            hud_slot_palette: None,
            captured_hud_speed: None,
            captured_hud_positions: None,
            lens_flare: true,
            glow_texture: None,
            cloud_texture: None,
            sky_cloud_texture: None,
            sky_pano_textures: Vec::new(),
            pending_cam_arc: std::env::var("NFS4_CAM_ARC")
                .ok()
                .and_then(|v| v.parse::<f32>().ok()),
            panorama_texture: None,
            journal_pano: Vec::new(),
            journal_sky_plan: Vec::new(),
            journal_scene_overlay: Vec::new(),
            journal_hud_plan: Vec::new(),
            journal_trf_tex: Vec::new(),
            journal_ovr_tex: None,
            journal_ovr125_tex: None,
            sfx_scale: 1.0,
            cull_distance: 20000.0,
            max_detail: true,
            live_mirror: true,
            logical_rect: (0, 0, 0.0, 0.0),
            wrong_way_timer: 0.0,
            wrong_way: false,
            tunnel_reverb: 0.35,
            track_texture_names: Vec::new(),
            police_enabled: false,
            selftest_mode: false,
            probe_done: false,
            hide_car: false,
            hide_opponents: false,
            countdown_camera_kind: None,
            car_bounds: None,
            player_name: "RIVER".into(),
            rival_spacing: 13.85,
            rival_arcs: Vec::new(),
            car_dist: 0.0,
            car_scale: 1.0,
            car_dy: 0.0,
            clock_frozen: false,
            captured_freeze: false,
            captured_poststart_hud: false,
            hud_gear_label: None,
            debug_captured_proj: None,
            time_alpha: 255,
            ghost_keys: Vec::new(),
            ghost_vroad: Vec::new(),
            vroad_pts: Vec::new(),
            road_visible_window_debug: None,
            marking_visible_window_debug: None,
            frd_markings_active: false,
            global_horizon_polys_debug: Vec::new(),
            global_horizon_original_indices_debug: HashMap::new(),
            global_horizon_front_filter_debug: false,
            global_horizon_front_logged_debug: false,
            global_horizon_cull_vertices_debug: std::collections::HashSet::new(),
            static_frd_quad_debug: Vec::new(),
            static_frd_quad_original_indices_debug: HashMap::new(),
            static_frd_quad_filter_debug: false,
            static_frd_quad_exact_debug: false,
            static_frd_sector_allowed_debug: None,
            static_frd_sector_layer_mask_debug: false,
            sector_rule_blocks: Vec::new(),
            sector_rule_neighbours: Vec::new(),
            sector_rule_outcome: None,
            sector_rule_hidden_billboards: Vec::new(),
            sector_rule_logged: false,
            static_frd_quad_logged_debug: false,
            ghost_active: false,
            ghost_t: 0.0,
            reverb_active: false,
            menu_text_bias: -0.55,
            menu_text_align: 1,
            audio_engine_scale: 1.0,
            audio_sfx_scale: 1.0,
            audio_master: 1.0,
            audio_speech_scale: 1.0,
            pending_slider: None,
            lod_near: 2000.0,
            lod_far: 4000.0,
            camera_mode: 0,
            menu_data: None,
            quit_requested: false,
            track_data: None,
            car_name: None,
            texts: None,
            menu_language: "ENG".into(),
            rivals: Vec::new(),
            traffic: Vec::new(),
            police: None,
            police_pos: glam::Vec3::ZERO,
            siren_voice: None,
            skid_marks: Vec::new(),
            last_player_s: 0.0,
            tunnel_roof: Vec::new(),
            tunnel_lights: Vec::new(),
            steer_bias: 0.0,
            lateral_offset: 0.0,
            wall_hits: 0,
            race: RaceState::default(),
            env: None,
            fog_enabled: true,
            fog_mode: crate::scene::FogMode::Exp,
            fog_density: 0.006,
            fog_start: 300.0,
            fog_end: 0.0,
            gpu_fog: true,
            // Retail colour path: fragment = FRD shading colour * texture.
            // The old directional/ambient CPU lighting was reference-image
            // tuned and, at the HILLS grid, false-positive tunnel grading
            // (inside_tunnel raycast hit).  Opt in with render.lighting=true.
            lighting_enabled: false,
            captured_own_basis: None,
            captured_own_paint: None,
            billboards_enabled: true,
            foliage_alpha_ref: 0.35,
            gamma: 1.0,
            geom_gain: 1.0,
            alpha_test: None,
            audio: None,
            engine_voices: Vec::new(),
            music_voice: None,
            audio_rate: 48_000,
            engine_slots: 0,
            skid_voice: None,
            impact_cooldown: 0.0,
            skid_triggers: 0,
            impact_triggers: 0,
            sky_enabled: true,
            start: Instant::now(),
            last_log: Instant::now(),
            frames: 0,
            frames_presented: 0,
            sim_clock: crate::timing::FixedTick64::new(),
            fps: 0.0,
            frontend: None,
            frontend_data: None,
            frontend_art: frontend_draw::FrontendArt::default(),
            rival_difficulty_bonus: 0.0,
            frontend_loaded_track: None,
        })
    }

    pub fn set_drive_mode(&mut self, on: bool) {
        self.drive_mode = on;
    }

    /// True when the camera sits inside a TUB* geometry box (tunnel/overpass).
    #[allow(clippy::chunks_exact_to_as_chunks)]
    pub(crate) fn inside_tunnel(&self) -> bool {
        let p = self.camera.position;
        if std::env::var("NFS4_FORCE_TUNNEL").is_ok() {
            return true;
        }
        if std::env::var("NFS4_TUNNEL_PROBE").is_ok() {
            let mut best = (f32::MAX, glam::Vec3::ZERO);
            for r in &self.tunnel_roof {
                let d = (r.x - p.x).powi(2) + (r.z - p.z).powi(2);
                if d < best.0 {
                    best = (d, *r);
                }
            }
            log::info!(
                "tunnel probe: cam {:?} nearest roof {:?} dist {:.1} dy {:.1}",
                p,
                best.1,
                best.0.sqrt(),
                best.1.y - p.y
            );
        }
        if self.tunnel_roof.iter().any(|r| {
            (r.x - p.x).abs() < 9.0
                && (r.z - p.z).abs() < 9.0
                && r.y > p.y + 2.5
                && r.y < p.y + 14.0
        }) {
            return true;
        }
        // No TUB* metadata on every track: cast a short ray upwards and treat
        // any geometry within 15 m as a roof/overpass.
        let dir = glam::Vec3::Y;
        for batch in &self.scene.batches {
            for tri in batch.indices.chunks_exact(3) {
                let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                let (Some(v0), Some(v1), Some(v2)) = (
                    self.scene.vertices.get(i0),
                    self.scene.vertices.get(i1),
                    self.scene.vertices.get(i2),
                ) else {
                    continue;
                };
                let (p0, p1, p2) = (v0.position, v1.position, v2.position);
                let e1 = p1 - p0;
                let e2 = p2 - p0;
                let h = dir.cross(e2);
                let det = e1.dot(h);
                if det.abs() < 1e-6 {
                    continue;
                }
                let inv = 1.0 / det;
                let sv = p - p0;
                let u = sv.dot(h) * inv;
                if !(0.0..=1.0).contains(&u) {
                    continue;
                }
                let q = sv.cross(e1);
                let v = dir.dot(q) * inv;
                if v < 0.0 || u + v > 1.0 {
                    continue;
                }
                let t = e2.dot(q) * inv;
                if t > 0.0 && t < 15.0 {
                    return true;
                }
            }
        }
        false
    }

    pub(crate) fn draw_tunnel_lights(&mut self, vp: &glam::Mat4, lw: f32, lh: f32) -> Result<()> {
        if self.tunnel_lights.is_empty() {
            return Ok(());
        }
        let mut rvx = Vec::with_capacity(self.tunnel_lights.len() * 4);
        for (p, color) in &self.tunnel_lights {
            let half = glam::Vec3::new(0.45, 0.0, 0.18);
            for corner in [
                *p - half,
                *p + glam::Vec3::new(half.x, 0.0, -half.z),
                *p + half,
                *p + glam::Vec3::new(-half.x, 0.0, half.z),
            ] {
                let clip = *vp * corner.extend(1.0);
                rvx.push(Rvx::from_clip(clip, lw, lh, *color, 0.5, 0.5));
            }
        }
        let first = self.thrash.upload_vertices(&rvx);
        let mut indices = Vec::with_capacity(self.tunnel_lights.len() * 6);
        for q in 0..self.tunnel_lights.len() as u32 {
            let b = q * 4;
            indices.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
        }
        self.thrash.state.depth_test = true;
        self.thrash.set_texture(None);
        self.thrash.draw_indices(first, &indices, [1.0; 4])?;
        Ok(())
    }

    /// Screen-space sun glare + ghosts when the sun is in view.
    pub(crate) fn draw_lens_flare(&mut self, vp: &glam::Mat4, lw: f32, lh: f32) -> Result<()> {
        let Some(env) = self.env.clone() else {
            return Ok(());
        };
        // Overcast tracks have no visible sun disc; the flare would render as a
        // flat quad and never appears in the reference shots.
        if env.cloud_bright > 100 {
            return Ok(());
        }
        let Some(glow) = self.glow_texture else {
            return Ok(());
        };
        // `[sun] angleTheta/angleRho` place the glow; the light direction is the
        // separate [light] pair.
        let dir = glam::Vec3::new(
            env.sun_theta.cos() * env.sun_rho.sin(),
            env.sun_theta.sin(),
            -env.sun_theta.cos() * env.sun_rho.cos(),
        )
        .normalize_or_zero();
        let clip = *vp * (dir * 900.0).extend(1.0);
        if clip.w <= 0.0 {
            return Ok(());
        }
        let ndc = clip.truncate() / clip.w;
        if ndc.x.abs() > 1.2 || ndc.y.abs() > 1.2 {
            return Ok(());
        }
        let sx = (0.5 + ndc.x * 0.5) * lw;
        let sy = (0.5 + ndc.y * 0.5) * lh;
        let cxs = lw * 0.5;
        let cys = lh * 0.5;
        let vec = glam::Vec2::new(cxs - sx, cys - sy);
        self.thrash.state.depth_test = false;
        self.thrash.set_texture(Some(glow));
        for (t, size, alpha) in [
            (0.0f32, 220.0f32, 0x70FF_E8B0u32),
            (0.45, 90.0, 0x40FF_E8B0),
            (0.75, 55.0, 0x30FF_C890),
            (1.15, 130.0, 0x28FF_E8B0),
        ] {
            let gx = sx + vec.x * t;
            let gy = sy + vec.y * t;
            self.thrash.draw_quad(
                gx - size * 0.5,
                gy - size * 0.5,
                size,
                size,
                [0.0, 0.0, 1.0, 1.0],
                alpha,
                [1.0; 4],
            )?;
        }
        self.thrash.set_texture(None);
        Ok(())
    }

    /// Forest texture cards (TRB/TRF) are ordinary static FRD batches.
    /// Round 318 numeric evidence: journal draw 1638..1697 (TRB1..4, 11 engine
    /// batches at 8.3..153 m from the countdown camera) are genuinely drawn in
    /// the same frame with the normal scene states.  The old `<200 m` skip was
    /// a screenshot heuristic, not a retail rule; only the explicit
    /// NFS4_NO_BACKDROP diagnostic switch may skip these batches now.
    pub(crate) fn is_backdrop(&self, key: &str) -> bool {
        key.strip_prefix("tr:")
            .and_then(|n| n.parse::<usize>().ok())
            .and_then(|i| self.track_texture_names.get(i))
            .map(|n| n.starts_with("TRB") || n.starts_with("TRF"))
            .unwrap_or(false)
    }

    /// Per-material tint: the retail data bakes dirt shoulders (SHD*) that read
    /// far too bright next to grass; darken them toward the reference verge.
    /// TR.INI slice fog for the camera position: find the nearest VRoad sample and
    /// interpolate the `[fog region N]` start/centre/end colour and density.
    pub(crate) fn slice_fog_at(&self, pos: glam::Vec3) -> Option<SliceFog> {
        let env = self.env.as_ref()?;
        if env.fog_regions.is_empty() || self.vroad_pts.is_empty() {
            return None;
        }
        let mut best = 0usize;
        let mut bd = f32::MAX;
        for (i, p) in self.vroad_pts.iter().enumerate() {
            let d = (*p - pos).length_squared();
            if d < bd {
                bd = d;
                best = i;
            }
        }
        let slice = best as f32;
        for r in &env.fog_regions {
            if slice < r.start_slice || slice > r.end_slice {
                continue;
            }
            let (a, b, t) = if slice <= r.center_slice {
                (
                    (r.start_color, r.start_density),
                    (r.center_color, r.center_density),
                    (slice - r.start_slice) / (r.center_slice - r.start_slice).max(1e-3),
                )
            } else {
                (
                    (r.center_color, r.center_density),
                    (r.end_color, r.end_density),
                    (slice - r.center_slice) / (r.end_slice - r.center_slice).max(1e-3),
                )
            };
            let t = t.clamp(0.0, 1.0);
            let mut color = [0.0f32; 3];
            for (dst, (ca, cb)) in color.iter_mut().zip(a.0.iter().zip(b.0.iter())) {
                *dst = (*ca as f32 * (1.0 - t) + *cb as f32 * t) * (1.0 / 255.0);
            }
            let density = a.1 * (1.0 - t) + b.1 * t;
            return Some(SliceFog { color, density });
        }
        None
    }

    pub(crate) fn batch_tint(&self, key: &str) -> [f32; 4] {
        if std::env::var("NFS4_TEX_ID").is_ok() {
            let idx = key
                .strip_prefix("tr:")
                .and_then(|n| n.parse::<u32>().ok())
                .unwrap_or(0);
            let name = self
                .track_texture_names
                .get(idx as usize)
                .map(String::as_str)
                .unwrap_or("?");
            let r = ((idx * 37) % 200 + 40) as f32 / 255.0;
            let g = ((idx * 73) % 200 + 40) as f32 / 255.0;
            let b = ((idx * 109) % 200 + 40) as f32 / 255.0;
            log::info!("texid {idx} {name} tint {r:.3} {g:.3} {b:.3}");
            return [r, g, b, 1.0];
        }
        // Retail fragment shader has no per-material tint: it multiplies the
        // vertex diffuse colour (the FRD shading value) by the sampled texture.
        // The name-keyed constants below were reference-screenshot tuning
        // (SHD 0.75, WEL 1.45, RN 1.9, ...); they must not be the default.
        // They stay available only as an explicit legacy diagnostic.
        if std::env::var("NFS4_LEGACY_MATERIAL_TINT").is_err() {
            return retail_material_tint();
        }
        let name = key
            .strip_prefix("tr:")
            .and_then(|n| n.parse::<usize>().ok())
            .and_then(|i| self.track_texture_names.get(i))
            .map(String::as_str)
            .unwrap_or("");
        let envf = |k: &str, d: f32| -> f32 {
            std::env::var(k)
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(d)
        };
        if name.starts_with("SHD") || name.starts_with("SN") {
            let t = envf("NFS4_SHD_TINT", 0.75);
            [t, t, t * 0.97, 1.0]
        } else if name.starts_with("GRB") {
            let r = envf("NFS4_GRB_R", 1.0);
            let g = envf("NFS4_GRB_G", 1.0);
            let b = envf("NFS4_GRB_B", 1.0);
            [r, g, b, 1.0]
        } else if name.starts_with("GRS") || name.starts_with("CLA") {
            let k = envf("NFS4_GRASS_TINT", 0.78);
            [k, k * 1.077, k * 1.0, 1.0]
        } else if name.starts_with("GRC") {
            // Tunnel-wall stone: the sheet is a dark olive (68,83,31) where the
            // reference's cut-and-cover reads as light grey concrete (159,167,180).
            // Per-channel tint pulls it toward neutral grey (NFS4_GRC_R/G/B).
            let r = envf("NFS4_GRC_R", 1.0);
            let g = envf("NFS4_GRC_G", 1.0);
            let b = envf("NFS4_GRC_B", 1.0);
            [r, g, b, 1.0]
        } else if name == "RN08" || name == "RN09" {
            // Tunnel rock interior: lighter and slightly blue like the reference.
            let k = envf("NFS4_RN_TINT", 1.95);
            [k, k, k * 1.05, 1.0]
        } else if name.starts_with("RUN") {
            let k = envf("NFS4_RU_TINT", 1.0);
            let b = envf("NFS4_RU_BLUE", 1.0);
            [k, k, k * b, 1.0]
        } else if name.starts_with("RC") || name.starts_with("RN") {
            [1.90, 1.86, 1.80, 1.0]
        } else if name.starts_with("CA0") || name.starts_with("CA1") {
            [0.92, 1.02, 1.10, 1.0]
        } else if name.starts_with("WEL") {
            // Near-field asphalt reads too dark against the baked blue shading.
            let t = envf("NFS4_WEL_TINT", 1.45);
            [t, t, t * 1.034, 1.0]
        } else if name.starts_with("FNC") {
            // White picket texture: the uk_road reference fence is white wood,
            // so keep the original light tint instead of a dark iron look.
            [0.92, 0.92, 0.88, 1.0]
        } else {
            [1.0; 4]
        }
    }

    /// Raycast a screen pixel against the track mesh and log the hit triangle
    /// (batch texture name + world positions) for material debugging.
    #[allow(clippy::chunks_exact_to_as_chunks)]
    pub(crate) fn probe_screen(&self, vp: &glam::Mat4, lw: f32, lh: f32, px: f32, py: f32) {
        let ndc = glam::Vec2::new(px / lw * 2.0 - 1.0, py / lh * 2.0 - 1.0);
        let inv = vp.inverse();
        let a = inv * glam::Vec4::new(ndc.x, ndc.y, 0.0, 1.0);
        let b = inv * glam::Vec4::new(ndc.x, ndc.y, 1.0, 1.0);
        let a = a.truncate() / a.w;
        let b = b.truncate() / b.w;
        let dir = (b - a).normalize_or_zero();
        let mut best: Option<(f32, &str, [glam::Vec3; 3])> = None;
        for batch in &self.scene.batches {
            let name = batch
                .texture
                .strip_prefix("tr:")
                .and_then(|n| n.parse::<usize>().ok())
                .and_then(|i| self.track_texture_names.get(i))
                .map(String::as_str)
                .unwrap_or(batch.texture.as_str());
            for tri in batch.indices.chunks_exact(3) {
                let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                let (Some(v0), Some(v1), Some(v2)) = (
                    self.scene.vertices.get(i0),
                    self.scene.vertices.get(i1),
                    self.scene.vertices.get(i2),
                ) else {
                    continue;
                };
                let p0 = v0.position;
                let p1 = v1.position;
                let p2 = v2.position;
                let e1 = p1 - p0;
                let e2 = p2 - p0;
                let h = dir.cross(e2);
                let det = e1.dot(h);
                if det.abs() < 1e-6 {
                    continue;
                }
                let inv_det = 1.0 / det;
                let sv = a - p0;
                let u = sv.dot(h) * inv_det;
                if !(0.0..=1.0).contains(&u) {
                    continue;
                }
                let q = sv.cross(e1);
                let v = dir.dot(q) * inv_det;
                if v < 0.0 || u + v > 1.0 {
                    continue;
                }
                let t = e2.dot(q) * inv_det;
                if t > 0.0 && best.map(|b| t < b.0).unwrap_or(true) {
                    best = Some((t, name, [p0, p1, p2]));
                }
            }
        }
        match best {
            Some((t, name, p)) => log::info!(
                "probe ({px},{py}) -> {name} t={t:.2} p0={:?} p1={:?} p2={:?}",
                p[0],
                p[1],
                p[2]
            ),
            None => log::info!("probe ({px},{py}) -> no hit"),
        }
    }

    pub(crate) fn apply_tunnel_reverb(&mut self) {
        let forced = std::env::var("NFS4_REVERB_TEST").is_ok();
        let inside = forced || self.inside_tunnel();
        let wet = if inside { self.tunnel_reverb } else { 0.0 };
        if let Some(audio) = &self.audio {
            if let Ok(mut st) = audio.lock() {
                st.mixer.set_reverb(self.audio_rate, wet);
            }
        }
        if inside != self.reverb_active {
            log::info!("tunnel reverb -> {wet:.2}");
            self.reverb_active = inside;
        }
    }
}
