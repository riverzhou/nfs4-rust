use super::*;

impl Engine {
    pub fn render(&mut self) -> Result<bool> {
        log::debug!("frame begin");
        if !self.thrash.begin_frame()? {
            return Ok(false);
        }
        self.debug_apply_road_visible_window();
        self.debug_apply_marking_visible_window();
        log::debug!("frame acquired");
        self.thrash.set_clear_color(self.clear_color);
        self.thrash.clear_window();
        self.thrash.flush_pending()?;
        if let Some((x, y, w, h, pixels)) = self.pending_rect.take() {
            self.thrash.write_rect(x, y, w, h, &pixels)?;
        }
        if self.selftest_mode {
            // THRASH primitive self-test: no world/HUD, only the queued blits so
            // writerect/lockwindow results are not overdrawn by the scene.
            if let Some((x, y, w, h, pixels)) = self.pending_rect_top.take() {
                self.thrash.write_rect(x, y, w, h, &pixels)?;
            }
            self.thrash.end_frame()?;
            self.frames_presented += 1;
            return Ok(true);
        }

        // The demo front end replaces the whole race frame (title, menus,
        // loading, pause, results). It uses the same 4:3 letterbox rule.
        let (w_extent, h_extent) = self.thrash.extent();
        if self.frontend_overlay_active() {
            let target = 4.0f32 / 3.0;
            let screen_aspect = w_extent as f32 / h_extent.max(1) as f32;
            let (lw, lh) = if self.widescreen {
                (w_extent as f32, h_extent as f32)
            } else if screen_aspect > target {
                (h_extent as f32 * target, h_extent as f32)
            } else {
                (w_extent as f32, w_extent as f32 / target)
            };
            let ox = ((w_extent as f32 - lw) * 0.5) as u32;
            let oy = ((h_extent as f32 - lh) * 0.5) as u32;
            self.logical_offset = (ox, oy);
            self.thrash.set_logical_rect(ox, oy, lw as u32, lh as u32);
            self.logical_rect = (ox, oy, lw, lh);
            self.draw_frontend(lw, lh)?;
            if let Some((x, y, ww, hh, pixels)) = self.pending_rect_top.take() {
                self.thrash.write_rect(x, y, ww, hh, &pixels)?;
            }
            self.thrash.end_frame()?;
            self.frames += 1;
            self.frames_presented += 1;
            return Ok(true);
        }

        // NFS4 draws a 4:3 frame; the reference screenshots show it letterboxed
        // inside 16:9. Render the scene + HUD in a centred 4:3 logical viewport.
        let (w, h) = self.thrash.extent();
        let target = 4.0f32 / 3.0;
        let screen_aspect = w as f32 / h.max(1) as f32;
        let (lw, lh) = if self.widescreen {
            (w as f32, h as f32)
        } else if screen_aspect > target {
            (h as f32 * target, h as f32)
        } else {
            (w as f32, w as f32 / target)
        };
        let ox = ((w as f32 - lw) * 0.5) as u32;
        let oy = ((h as f32 - lh) * 0.5) as u32;
        self.logical_offset = (ox, oy);
        if std::env::var("NFS4_LOG_CANVAS").is_ok() {
            log::info!(
                "canvas frame {w}x{h} logical {lw}x{lh} offset ({ox},{oy}) wide {}",
                self.widescreen
            );
        }
        self.thrash.set_logical_rect(ox, oy, lw as u32, lh as u32);
        self.logical_rect = (ox, oy, lw, lh);
        let aspect = lw / lh.max(1.0);
        // Retail's camera basis (gstate camera_pose.right) is the screen-right
        // direction, i.e. NFS4 uses the Direct3D left-handed view convention.
        // Our glam look_at_rh maps that row to screen-left (confirmed by the
        // first rival: its dump world position projects to x=2497 with +right,
        // matching the silver car in the capture). Negating clip x converts the
        // main 3D view to that convention; HUD/2D draws (screen-space) are not
        // affected. NFS4_NO_FLIP_X=1 restores the old mirrored view for A/B.
        let flip_x = std::env::var("NFS4_NO_FLIP_X").is_err();
        let vp: Mat4 = if flip_x {
            Mat4::from_scale(glam::Vec3::new(-1.0, 1.0, 1.0)) * self.camera.view_projection(aspect)
        } else {
            self.camera.view_projection(aspect)
        };
        // Round 657: the retail static-chunk path (`sub_437770` -> `sub_454100`)
        // does NOT multiply by an f32 view-projection matrix. It accumulates the
        // world->camera dot product in x87 double and adds the view-context
        // translation (`f32(-dot64(position, basis))`, `sub_43C1C0`), rounding
        // once per component. `RetailView` reproduces that for the main scene;
        // the legacy Mat4 path remains for NO_FLIP_X and the rear mirror.
        let retail_view = (flip_x && crate::projection::retail_view_affine_enabled())
            .then(|| crate::projection::RetailView::from_camera(&self.camera, lw, lh));
        // pairfinal `projection.center.y = 0x447f0000` (1020 at 2160p), not the
        // glam h/2 = 1080: the retail render path shifts NDC y by -1/18. The
        // shift is memory-derived (`0x680F9C`), independent of x-flip; the
        // matching vertical clip window is 120..2040 (see scene::clip_plane).
        let vp = crate::projection::with_retail_principal_point(vp);
        // Spherical sky dome: a 3D cylinder cap coloured by height and azimuth so
        // hrzSunColor can tint the sun's side, which screen-space bands cannot do.
        self.thrash.set_fullframe_group("sky");
        if self.sky_enabled {
            // The sky is a backdrop, not scene geometry: disable the scene fog for
            // these quads, otherwise the far-distance vertices blend towards the
            // fog colour and the gradient is washed out.
            self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            // Stable overcast sky: three opaque bands (no blend, no vertex
            // ring reliance) so every frame gets the same sky.
            self.thrash.state.depth_test = false;
            self.thrash.set_texture(None);
            // Journal NFS4MEMJ frame1455 sky draw 0 (`sky_plan.txt`): 16
            // vertices / 24 indices, colour 0xFF000000, z=0, rhw=1.  The
            // first 12 indices collapse onto the x=0 / x=3840 columns; only
            // the top (y 0..120) and bottom (y 2040..2160) bars have area.
            // State snapshot 0: depth test off, zwrite on, fog on with key14
            // density 255 (1/255) and key15 fog colour 0xFF9696C8, gamma
            // 0x3F7B9DCF.  The bars are fogged opaque black (~RGB(0,0,1)).
            // The engine used to paint its gradient over the top strip, so
            // the retail black band was never visible.
            let sky_fog_rgb = self
                .env
                .as_ref()
                .map(|e| e.fog_color)
                .unwrap_or([150, 150, 200]);
            // Round716: retail's FogColor() divides by 255.0 in the shader and
            // the NVIDIA compiler lowers that constant division to a multiply
            // by 1/255 (0x3b808081); 200 -> 0x3f48c8ca instead of the CPU
            // correctly-rounded 0x3f48c8c9.  Match the GPU value here too.
            let sky_fog_f = [
                sky_fog_rgb[0] as f32 * (1.0 / 255.0),
                sky_fog_rgb[1] as f32 * (1.0 / 255.0),
                sky_fog_rgb[2] as f32 * (1.0 / 255.0),
            ];
            self.thrash.state.depth_write = true;
            self.thrash
                .set_state(nfs4_gfx::thrash::state::GAMMA, self.gamma);
            self.thrash.set_fog(2, 1.0 / 255.0, 0.0, 1000.0, sky_fog_f);
            let (sky0_verts, sky0_indices) = sky::retail_sky_backdrop(lw, lh);
            self.thrash
                .draw_mesh(&sky0_verts, &sky0_indices, [1.0; 4])?;
            self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            // Every journal sky draw 1..99 has y in [120, 2040] (4K).  Keep
            // the engine's generated sky approximation inside that same
            // content window so it cannot cover the draw-0 bars.
            let real_sky_layers =
                self.sky_cloud_texture.is_some() && self.sky_pano_textures.len() == 8;
            let draw_sky_rect = |t: &mut ThrashDriver,
                                 x: f32,
                                 y0: f32,
                                 w: f32,
                                 y1: f32,
                                 uv: [f32; 4],
                                 color: u32,
                                 tint: [f32; 4]|
             -> Result<()> {
                // When the real journal-equivalent layers are available
                // (HILLS), every old gradient/cloud/streak approximation is
                // superseded by the upper/slot205/lower/panorama generators.
                if real_sky_layers {
                    return Ok(());
                }
                if let Some((cy0, cy1)) = sky::clip_sky_band(y0, y1, lh) {
                    // Same quad as draw_quad, but with the journal-measured
                    // untextured sky depth (z≈0.9993) instead of the legacy
                    // z=0 shortcut; away from the slot205 cloud layer the
                    // engine then reports the same z layer as journal.
                    let z = sky::SKY_APPROX_Z;
                    let verts = [
                        Rvx::new(x, cy0, z, 1.0, color, uv[0], uv[1]),
                        Rvx::new(x + w, cy0, z, 1.0, color, uv[2], uv[1]),
                        Rvx::new(x + w, cy1, z, 1.0, color, uv[2], uv[3]),
                        Rvx::new(x, cy1, z, 1.0, color, uv[0], uv[3]),
                    ];
                    t.draw_mesh(&verts, &[0u32, 1, 2, 0, 2, 3], tint)?;
                }
                Ok(())
            };
            // A bare "RRGGBB" is opaque: without this the parsed value keeps alpha
            // zero and the band draws nothing at all, which is why years of sky
            // parameter sweeps measured no change.
            let hexenv = |k: &str, d: u32| -> u32 {
                std::env::var(k)
                    .ok()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    .map(|c| if c <= 0x00FF_FFFF { 0xFF00_0000 | c } else { c })
                    .unwrap_or(d)
            };
            // Sky colours come from the track environment (TR.INI
            // hrzSkyTopColor / sky_bottom / fogColor, imported to
            // cache/env/<TRACK>.yaml), not from per-scene constants.
            let env = self.env.clone();
            let pack = |c: [u8; 3], a: u8| -> u32 {
                ((a as u32) << 24) | ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32
            };
            let (top_c, bot_c, fog_c) = match env {
                Some(e) => (e.sky_top, e.sky_bottom, e.fog_color),
                None => ([160, 160, 200], [102, 117, 115], [150, 150, 200]),
            };
            let mix = |a: [u8; 3], b: [u8; 3], t: f32| -> [u8; 3] {
                [
                    (a[0] as f32 * (1.0 - t) + b[0] as f32 * t) as u8,
                    (a[1] as f32 * (1.0 - t) + b[1] as f32 * t) as u8,
                    (a[2] as f32 * (1.0 - t) + b[2] as f32 * t) as u8,
                ]
            };
            // The scene pass applies the output gamma (state 46), so pre-compensate
            // the sky colours: the displayed sky then equals the authored TR.INI
            // value instead of being brightened by the gamma curve.
            let precomp = std::env::var("NFS4_SKY_PRECOMP").is_ok();
            let gk = if precomp && self.gamma > 0.01 {
                1.0 / self.gamma
            } else {
                1.0
            };
            let pre = |c: u32| -> u32 {
                let ch = |sh: u32| -> u32 {
                    let v = ((c >> sh) & 0xFF) as f32 / 255.0;
                    ((v.powf(gk) * 255.0).clamp(0.0, 255.0) as u32) << sh
                };
                (c & 0xFF00_0000) | ch(16) | ch(8) | ch(0)
            };
            let top = std::env::var("NFS4_SKY_TOP")
                .ok()
                .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                // Same trap as the band colours: a bare RRGGBB has alpha zero.
                .map(|c| if c <= 0x00FF_FFFF { 0xFF00_0000 | c } else { c })
                .unwrap_or_else(|| pre(pack(top_c, 0xFF)));
            let sky2 = hexenv("NFS4_SKY_2", pre(pack(mix(top_c, bot_c, 0.45), 0xFF)));
            let sky3 = hexenv("NFS4_SKY_3", pre(pack(bot_c, 0xFF)));
            let sky4 = hexenv("NFS4_SKY_4", pre(pack(fog_c, 0xFF)));
            let top_end = std::env::var("NFS4_SKY_TOP_END")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(0.08);
            // Only the topmost boundary is adjustable: the two below it sit under
            // the horizon in every reference view, so sweeping them changes nothing
            // (0.35 and 0.55 both measure 59.2467).
            let bands = [
                (0.0f32, top_end, top),
                (top_end, 0.45, sky2),
                (0.45, 0.70, sky3),
                // Journal draws 74..89 (112 untextured lower-sky vertices over
                // y 846.6..2040) all have the single colour 0xFF667573 =
                // hrzEarthBotColor, not the fog colour.  Keep the fog colour
                // only as the gradient endpoint inside the top 0.35 span.
                (0.70, 1.0, sky3),
            ];
            // The reference sky is one continuous vertical gradient, so each band is
            // optionally subdivided and blended into the next (NFS4_SKY_STEPS, 1 = flat).
            let steps: u32 = std::env::var("NFS4_SKY_STEPS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1u32)
                .max(1);
            let lerp = |a: u32, b: u32, t: f32| -> u32 {
                let ch = |c: u32, sh: u32| ((c >> sh) & 0xFF) as f32;
                let mix = |sh: u32| -> u32 {
                    let v = ch(a, sh) * (1.0 - t) + ch(b, sh) * t;
                    (v.clamp(0.0, 255.0) as u32) << sh
                };
                mix(24) | mix(16) | mix(8) | mix(0)
            };
            for (i, (y0, y1, col)) in bands.iter().enumerate() {
                // Journal draws 16..99 (cloud/panorama/lower sky) carry state
                // key21=1 and key14=765, i.e. exp fog with density 1/765 and
                // key15 colour 0xFF9696C8.  Draws 1..15 (upper gradient) have
                // fog off.  The engine's lower base bands cover the journal's
                // lower-sky range, so apply the same exp/765 fog there.
                if *y0 >= 0.45 - 1e-6 {
                    self.thrash.set_fog(2, 1.0 / 765.0, 0.0, 1000.0, sky_fog_f);
                } else {
                    self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
                }
                if steps == 1 {
                    draw_sky_rect(
                        &mut self.thrash,
                        0.0,
                        lh * y0,
                        lw,
                        lh * y1,
                        [0.0; 4],
                        *col,
                        [1.0; 4],
                    )?;
                    continue;
                }
                let next = bands.get(i + 1).map(|b| b.2).unwrap_or(*col);
                for k in 0..steps {
                    let t0 = k as f32 / steps as f32;
                    let t1 = (k + 1) as f32 / steps as f32;
                    let c = lerp(*col, next, t1);
                    draw_sky_rect(
                        &mut self.thrash,
                        0.0,
                        lh * (y0 + (y1 - y0) * t0),
                        lw,
                        lh * (y0 + (y1 - y0) * t1),
                        [0.0; 4],
                        c,
                        [1.0; 4],
                    )?;
                }
            }
            self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            if let Some(cloud) = self
                .cloud_texture
                .filter(|_| self.sky_cloud_texture.is_none())
            {
                self.thrash.set_texture(Some(cloud));
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                // Two bands of cloud cover, from the top of the frame down to
                // just above the horizon, so the sky reads as overcast rather
                // than as a few streaks.
                // Sample one quadrant of the cloud sheet per quad so the UVs
                // stay inside 0..1 (clamped samplers smeared edge texels before
                // and the clouds read as a flat tint).
                // Optional full-width band mask: the cloud sheet is stretched
                // across the sky with its alpha fading towards the horizon, which
                // is how the reference's sparse cloud bands read.
                let bands: u32 = std::env::var("NFS4_CLOUD_BANDS")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0u32);
                let mut quads: Vec<([f32; 4], f32, f32, f32, f32, u32)> = Vec::new();
                if bands > 0 {
                    let top = 0.0f32;
                    let bottom = 0.52f32;
                    for k in 0..bands {
                        let t0 = k as f32 / bands as f32;
                        let t1 = (k + 1) as f32 / bands as f32;
                        let a = (0.55 * (1.0 - t1 * 1.8).max(0.05) * 255.0) as u32;
                        quads.push((
                            [0.0, t0, 1.0, t1],
                            0.0,
                            top + (bottom - top) * t0,
                            1.0,
                            (bottom - top) / bands as f32,
                            0xFF00_0000 | (a << 24) | 0x00FF_FFFF,
                        ));
                    }
                } else {
                    for (uv, x0, y0, w, h) in [
                        ([0.0, 0.0, 0.5, 0.5], 0.00, 0.00, 0.55, 0.26),
                        ([0.5, 0.0, 1.0, 0.5], 0.45, 0.00, 0.55, 0.26),
                        ([0.0, 0.5, 0.5, 1.0], 0.00, 0.22, 0.55, 0.18),
                        ([0.5, 0.5, 1.0, 1.0], 0.45, 0.22, 0.55, 0.18),
                    ] {
                        quads.push((uv, x0, y0, w, h, 0xFFFF_FFFF));
                    }
                }
                for (uv, x0, y0, w, h, tint) in quads {
                    draw_sky_rect(
                        &mut self.thrash,
                        lw * x0,
                        lh * y0,
                        lw * w,
                        lh * (y0 + h),
                        uv,
                        tint,
                        [1.0; 4],
                    )?;
                }
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
            }
            self.thrash.set_texture(None);
            // Retail sky (`sub_4C9C30`): eight interpolated steps from
            // hrzSkyTopColor to hrzEarthBotColor, written into a 16-entry table
            // mirrored about the middle, so the visible sky is a two-colour
            // gradient over nine stops. NFS4_SKY_MODE=retail selects it.
            if std::env::var("NFS4_SKY_MODE")
                .map(|v| v == "retail")
                .unwrap_or(false)
            {
                let lerp = |a: u32, b: u32, t: f32| -> u32 {
                    let ch = |c: u32, sh: u32| ((c >> sh) & 0xFF) as f32;
                    let mix = |sh: u32| -> u32 {
                        let v = ch(a, sh) * (1.0 - t) + ch(b, sh) * t;
                        (v.clamp(0.0, 255.0) as u32) << sh
                    };
                    mix(24) | mix(16) | mix(8) | mix(0)
                };
                // The gradient only needs to cover the visible sky (above the
                // horizon); spreading it over the full frame flattens it
                // (NFS4_SKY_SPAN for A/B).
                let span: f32 = std::env::var("NFS4_SKY_SPAN")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    // 0.35 measured best: the gradient then spans just the visible
                    // sky instead of being spread thin over the whole frame.
                    .unwrap_or(0.35);
                for k in 0..8u32 {
                    let t = (k as f32 + 0.5) / 8.0;
                    // NFS4_SKY_CURVE bends the gradient (1.0 = linear).
                    let p: f32 = std::env::var("NFS4_SKY_CURVE")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(1.0);
                    let c = lerp(top, sky4, t.powf(p));
                    draw_sky_rect(
                        &mut self.thrash,
                        0.0,
                        lh * span * (k as f32 / 8.0),
                        lw,
                        lh * span * ((k + 1) as f32 / 8.0) + 1.0,
                        [0.0; 4],
                        c,
                        [1.0; 4],
                    )?;
                }
                // Clouds go back on top of the gradient.
                if let Some(cloud) = self
                    .cloud_texture
                    .filter(|_| self.sky_cloud_texture.is_none())
                {
                    self.thrash.set_texture(Some(cloud));
                    // The sky quads all sit at one depth; if the gradient's depth
                    // write is on, the cloud blend below fails the test and never
                    // shows in the main view (it only leaked through the mirror).
                    let dt = self.thrash.state.depth_test;
                    self.thrash.state.depth_test = false;
                    self.thrash
                        .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                    for (uv, x0, y0, w, h) in [
                        ([0.0, 0.0, 0.5, 0.5], 0.00, 0.00, 0.55, 0.26),
                        ([0.5, 0.0, 1.0, 0.5], 0.45, 0.00, 0.55, 0.26),
                        ([0.0, 0.5, 0.5, 1.0], 0.00, 0.22, 0.55, 0.18),
                        ([0.5, 0.5, 1.0, 1.0], 0.45, 0.22, 0.55, 0.18),
                    ] {
                        draw_sky_rect(
                            &mut self.thrash,
                            lw * x0,
                            lh * y0,
                            lw * w,
                            lh * (y0 + h),
                            uv,
                            0xFFFF_FFFF,
                            [1.0; 4],
                        )?;
                    }
                    self.thrash
                        .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
                    self.thrash.state.depth_test = dt;
                    // A second band above the first was tried for the treeline the data
                    // has no geometry for; at any height it costs six points, because
                    // the panoramas are brighter and busier than the sky they replace.
                    self.thrash.set_texture(None);
                }
            }
            // Soft cloud streaks: a handful of blended quads give the overcast
            // some structure without a cloud texture dependency.
            self.thrash
                .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
            // A flat band of hrzSunColor across the top was tried and costs 0.44
            // (21.14 -> 21.59): retail lays that colour on the sun's side of the
            // dome rather than as a uniform strip, so a band is the wrong shape.
            // Laying hrzSunColor on the sky as a gradient weighted towards the sun's
            // azimuth was tried too and costs 0.04 to 0.08 at usable strengths, so
            // the sun colour stays unused until the dome geometry itself is modelled.
            // A dark cap over the sky's top rows was tried and measures nothing: the
            // reference's top rows are dark but whatever covers that strip already
            // reproduces them, and at visible sizes the cap only adds error.
            let streaks_on =
                self.sky_cloud_texture.is_none() && std::env::var("NFS4_NO_STREAKS").is_err();
            // Second cloud band set: the reference's overcast fills the whole
            // sky with soft mottling, not just streaks at the top. Untextured
            // soft-alpha quads; the SKY.QFS sheet's alpha is keyed to zero so
            // its quads never blend into the main view.
            let band_gain: f32 = std::env::var("NFS4_CLOUD_BAND_GAIN")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.0);
            // NFS4_STREAK_GAIN scales the overcast streak alphas; the reference
            // cloud layers read stronger than the hand-picked 0x1E..0x3C taps.
            let streak_gain: f32 = std::env::var("NFS4_STREAK_GAIN")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.0);
            for (x0, y0, w, h, col, a) in [
                (0.00, 0.030, 0.50, 0.050, 0xFF9AA0B4, 0x14),
                (0.30, 0.055, 0.45, 0.045, 0xFF8E94A8, 0x16),
                (0.62, 0.040, 0.38, 0.050, 0xFFA2A8BC, 0x12),
                (0.05, 0.095, 0.48, 0.045, 0xFF9096AA, 0x15),
                (0.40, 0.115, 0.42, 0.040, 0xFF9CA2B6, 0x13),
                (0.70, 0.090, 0.30, 0.045, 0xFF888EA2, 0x17),
                (0.10, 0.150, 0.45, 0.040, 0xFFA6ACC0, 0x12),
                (0.45, 0.170, 0.40, 0.038, 0xFF9298AC, 0x14),
                (0.75, 0.145, 0.25, 0.042, 0xFF9EA4B8, 0x13),
                (0.02, 0.205, 0.46, 0.036, 0xFFAAB0C4, 0x11),
                (0.35, 0.225, 0.42, 0.034, 0xFF969CB0, 0x13),
                (0.66, 0.200, 0.34, 0.038, 0xFF8A90A4, 0x15),
                (0.00, 0.005, 0.30, 0.045, 0xFF86_8C9Eu32, 0x28),
                (0.22, 0.020, 0.26, 0.035, 0xFF8E_94A6, 0x24),
                (0.42, 0.008, 0.24, 0.040, 0xFF94_9AAE, 0x20),
                (0.62, 0.028, 0.30, 0.038, 0xFF7E_8496, 0x3C),
                (0.08, 0.060, 0.34, 0.030, 0xFF92_98AA, 0x2C),
                (0.36, 0.072, 0.30, 0.026, 0xFF9A_A0B2, 0x26),
                (0.60, 0.085, 0.34, 0.028, 0xFF8A_90A4, 0x2E),
                (0.05, 0.110, 0.42, 0.024, 0xFFD2_D6E2, 0x28),
                (0.40, 0.125, 0.38, 0.022, 0xFFC8_CCDA, 0x24),
                (0.72, 0.115, 0.26, 0.026, 0xFFDE_E2EC, 0x26),
                (0.14, 0.150, 0.50, 0.020, 0xFFCC_D0DC, 0x20),
                (0.55, 0.160, 0.40, 0.018, 0xFFD6_DAE6, 0x1E),
            ] {
                if !streaks_on {
                    continue;
                }
                let color = (((a as f32 * streak_gain * band_gain).min(255.0) as u32) << 24)
                    | (col & 0x00FF_FFFF);
                draw_sky_rect(
                    &mut self.thrash,
                    lw * x0,
                    lh * y0,
                    lw * w,
                    lh * (y0 + h),
                    [0.0; 4],
                    color,
                    [1.0; 4],
                )?;
            }
            self.thrash
                .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
            // Distant hill panorama from SKY.QFS, laid across the horizon behind
            // the terrain: the scene draws over it, so it only shows where the
            // data has no geometry.
            if let Some(pano) = self.panorama_texture {
                let top: f32 = std::env::var("NFS4_PANO_TOP")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.34);
                let height: f32 = std::env::var("NFS4_PANO_H")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.28);
                self.thrash.set_texture(Some(pano));
                draw_sky_rect(
                    &mut self.thrash,
                    lw * -0.05,
                    lh * top,
                    lw * 1.10,
                    lh * (top + height),
                    [0.0, 0.0, 1.0, 1.0],
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
                self.thrash.set_texture(None);
            }
            // Round320 journal draws 1..15: untextured palette-gradient upper
            // strip (`sub_4CB3E0`). 16 quads between y=0 and y=1300, top row
            // shifted +W, colours from the 17-entry `sub_4C9C30` palette
            // (index v=(i+5)%16).  Only emitted with the real layers.
            if real_sky_layers {
                let (right, up, forward) = match self.camera.exact_basis() {
                    Some([r, u, f]) => (r.to_array(), u.to_array(), f.to_array()),
                    None => {
                        let f = self.camera.forward();
                        let r = self.camera.right();
                        let u = r.cross(f).normalize();
                        (r.to_array(), u.to_array(), f.to_array())
                    }
                };
                // Round668 s4-p208bits: `sub_453F10` computes the projection
                // scale in double (`(height / tan(fov/2)) * 0.5`) and the
                // sky code must use that same f32 value as `flt_5B0950`.
                // The old f32 `1080/tan(fov/2)` is one ULP high at HILLS
                // (0x44b4da6f vs the dumped 0x44b4da6e): the 250 unclipped
                // grid rhw still matched (rhw = 1/v15 does not use the focal)
                // but every clipped cloud rhw inherited the 1-ULP x error
                // through the clip parameter `t` (Round668: 34/318 misses).
                let focal =
                    ((f64::from(2160.0) / (f64::from(self.camera.fov_y) * 0.5).tan()) * 0.5) as f32;
                self.thrash.set_texture(None);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 0u32);
                self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
                let draws = sky::upper_layer_draws(
                    self.camera.position.to_array(),
                    right,
                    up,
                    forward,
                    focal,
                    lh / 2160.0,
                );
                for (verts, indices) in &draws {
                    self.thrash.draw_mesh(verts, indices, [1.0; 4])?;
                }
            }
            // Retail sky slot205 cloud layer (`sub_4CD120 -> sub_4CE1A0 ->
            // sub_4CD850`): 13x13 memory cloud simulation grid
            // (`sky_cloud_data.rs`, 0x7C8B68 / 0x7C9354), projected through
            // the retail camera basis and clipped to the sky content window.
            // This is the independent engine path; the journal plan overlay
            // (`NFS4_JOURNAL_SKY_PLAN`) stays opt-in and is not used here.
            if let Some(cloud205) = self.sky_cloud_texture {
                let (right, up, forward) = match self.camera.exact_basis() {
                    Some([r, u, f]) => (r.to_array(), u.to_array(), f.to_array()),
                    None => {
                        let f = self.camera.forward();
                        let r = self.camera.right();
                        let u = r.cross(f).normalize();
                        (r.to_array(), u.to_array(), f.to_array())
                    }
                };
                // Round668 s4-p208bits: `sub_453F10` computes the projection
                // scale in double (`(height / tan(fov/2)) * 0.5`) and the
                // sky code must use that same f32 value as `flt_5B0950`.
                // The old f32 `1080/tan(fov/2)` is one ULP high at HILLS
                // (0x44b4da6f vs the dumped 0x44b4da6e): the 250 unclipped
                // grid rhw still matched (rhw = 1/v15 does not use the focal)
                // but every clipped cloud rhw inherited the 1-ULP x error
                // through the clip parameter `t` (Round668: 34/318 misses).
                let focal =
                    ((f64::from(2160.0) / (f64::from(self.camera.fov_y) * 0.5).tan()) * 0.5) as f32;
                // Round663 s4-p208cloud: debug-only same-run cloud state
                // overlay.  The retail 13x13 grid is re-randomised by the RNG
                // at race init, so a different retail dump cannot stand in
                // for the R505 tick451 run; its surviving draw2 vertex state
                // (post-clip, 312v) is injected verbatim here instead.
                let cloud_draws = if std::env::var("NFS4_CAPTURED_CLOUD_TICK451").is_ok() {
                    sky::cloud_tick451_overlay_draws(lw, lh)
                } else if std::env::var("NFS4_CAPTURED_CLOUD_GRID_RUN8").is_ok() {
                    // Round667 s4-p208run8: same-run cloud simulation grid
                    // (run8 tick450, static; scroll_v 0x3f2cccfa = tick451 v4 min v).
                    sky::cloud_layer_draws_run8(
                        self.camera.position.to_array(),
                        right,
                        up,
                        forward,
                        focal,
                        lh / 2160.0,
                    )
                } else if let Ok(captured_grid) = std::env::var("NFS4_CAPTURED_CLOUD_GRID_FILE") {
                    // Round723: same-run 1x-MSAA capture grid (0x7C8B68 2028 B
                    // + 0x7C9354 2028 B written verbatim by the state hook);
                    // the grid is per-run random, so it must come from the
                    // same run as the v4 buffer / RDC present.
                    match sky::cloud_layer_draws_captured_file(
                        &captured_grid,
                        self.camera.position.to_array(),
                        right,
                        up,
                        forward,
                        focal,
                        lh / 2160.0,
                    ) {
                        Some(draws) => draws,
                        None => {
                            log::error!(
                                "NFS4_CAPTURED_CLOUD_GRID_FILE {captured_grid}: grid read failed"
                            );
                            sky::cloud_layer_draws(
                                self.camera.position.to_array(),
                                right,
                                up,
                                forward,
                                focal,
                                lh / 2160.0,
                            )
                        }
                    }
                } else {
                    sky::cloud_layer_draws(
                        self.camera.position.to_array(),
                        right,
                        up,
                        forward,
                        focal,
                        lh / 2160.0,
                    )
                };
                if !cloud_draws.is_empty() {
                    self.thrash.set_texture(Some(cloud205));
                    self.thrash
                        .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                    self.thrash
                        .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 1u32);
                    self.thrash
                        .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 1u32);
                    self.thrash.set_fog(2, 1.0 / 765.0, 0.0, 1000.0, sky_fog_f);
                    for (verts, indices) in &cloud_draws {
                        self.thrash.draw_mesh(verts, indices, [1.0; 4])?;
                    }
                    self.thrash.set_texture(None);
                    self.thrash
                        .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
                    self.thrash
                        .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
                    self.thrash
                        .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 0u32);
                    self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
                }
            }
            // Round320 journal draws 74..89 (lower strip, `sub_4CB610`) and
            // 90..99 (panorama, `sub_4CB810`).  Kept after slot205 because the
            // journal draw order is draw0 -> upper(1..15) -> slot205(16..73)
            // -> lower(74..89) -> panorama(90..99).
            if real_sky_layers {
                let (right, up, forward) = match self.camera.exact_basis() {
                    Some([r, u, f]) => (r.to_array(), u.to_array(), f.to_array()),
                    None => {
                        let f = self.camera.forward();
                        let r = self.camera.right();
                        let u = r.cross(f).normalize();
                        (r.to_array(), u.to_array(), f.to_array())
                    }
                };
                // Round668 s4-p208bits: `sub_453F10` computes the projection
                // scale in double (`(height / tan(fov/2)) * 0.5`) and the
                // sky code must use that same f32 value as `flt_5B0950`.
                // The old f32 `1080/tan(fov/2)` is one ULP high at HILLS
                // (0x44b4da6f vs the dumped 0x44b4da6e): the 250 unclipped
                // grid rhw still matched (rhw = 1/v15 does not use the focal)
                // but every clipped cloud rhw inherited the 1-ULP x error
                // through the clip parameter `t` (Round668: 34/318 misses).
                let focal =
                    ((f64::from(2160.0) / (f64::from(self.camera.fov_y) * 0.5).tan()) * 0.5) as f32;
                self.thrash.set_texture(None);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 0u32);
                self.thrash.set_fog(2, 1.0 / 765.0, 0.0, 1000.0, sky_fog_f);
                let lower = sky::lower_layer_draws(
                    self.camera.position.to_array(),
                    right,
                    up,
                    forward,
                    focal,
                    lh / 2160.0,
                );
                for (verts, indices) in &lower {
                    self.thrash.draw_mesh(verts, indices, [1.0; 4])?;
                }
                // Panorama 197..204: SKY.QFS HDC0..HDC7, tile i uses texture
                // index (i+5)%8; alpha blend + fog 1/765 like the journal.
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 0u32);
                self.thrash.set_fog(2, 1.0 / 765.0, 0.0, 1000.0, sky_fog_f);
                let pano = sky::panorama_layer_draws(
                    self.camera.position.to_array(),
                    right,
                    up,
                    forward,
                    focal,
                    lh / 2160.0,
                );
                for (verts, indices, tex) in &pano {
                    let t = self.sky_pano_textures.get(*tex).copied();
                    self.thrash.set_texture(t);
                    self.thrash.draw_mesh(verts, indices, [1.0; 4])?;
                }
                self.thrash.set_texture(None);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 0u32);
                self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            }
            // NFS4MEMJ frame1455 draws 90..99: SKY.QFS HDC0..HDC7 (textures
            // 197..204; RGB equal to the journal shadows). They are skewed
            // trapezoids; use the journal's exact per-vertex x/y/z/rhw/u/v
            // (JOURNAL_PANO_DRAWS). All 10 draws share state table fog=on,
            // state14 = 0x2fd -> density 1/765; the sky gradient (draw 9) had
            // 1/255. With rhw~0.000862 (w~1160) that gives 1-exp(-1160/765)
            // ~= 0.78, the haze seen in the retail frame.
            if self.journal_pano.len() == 8 {
                let k = lh / 2160.0;
                self.thrash.set_fog(
                    2,
                    1.0 / 765.0,
                    0.0,
                    1000.0,
                    [0.588_235_3, 0.588_235_3, 0.784_313_7],
                );
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                for (tex_i, pts, idx) in JOURNAL_PANO_DRAWS {
                    let verts: Vec<Rvx> = pts
                        .iter()
                        .map(|&(x, y, z, rhw, u, v)| {
                            Rvx::new(x * k, y * k, z, rhw, 0xFFFF_FFFF, u, v)
                        })
                        .collect();
                    self.thrash.set_texture(Some(self.journal_pano[*tex_i]));
                    self.thrash.draw_mesh(&verts, idx, [1.0; 4])?;
                }
                self.thrash.set_texture(None);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
                self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            }
            // Full memory sky plan (draws 0..99) when NFS4_JOURNAL_SKY_PLAN is
            // set: this is the exact journal sky replacing the approximations
            // above; it overwrites them in draw order.
            if !self.journal_sky_plan.is_empty() {
                self.draw_journal_sky_plan(lh)?;
            }
            self.thrash.state.depth_test = true;
            // The screen-space sky quads draw with depth test off + zwrite on
            // (retail key4=0 keeps 106=1) at z=0, so they wrote nearest depth
            // and would reject the whole 3D scene. Undo that depth before the
            // scene is drawn.
            self.thrash.clear_depth_rect(
                self.logical_offset.0,
                self.logical_offset.1,
                lw as u32,
                lh as u32,
            );
        }
        self.thrash.set_fullframe_group("scene");

        let tex_id_dbg = std::env::var("NFS4_TEX_ID").is_ok();
        let src_id_dbg = std::env::var("NFS4_SRC_ID").is_ok();
        let slice_fog = self.slice_fog_at(self.camera.position);
        if std::env::var("NFS4_FOG_DEBUG").is_ok() {
            log::info!("slice fog: {:?}", slice_fog.map(|f| (f.density, f.color)));
        }
        let mut fog = if self.fog_enabled
            && !tex_id_dbg
            && !src_id_dbg
            && std::env::var("NFS4_NO_FOG").is_err()
        {
            self.env.clone().map(|env| Fog {
                camera: self.camera.position,
                color: match slice_fog {
                    Some(sf) => sf.color,
                    None => {
                        let f = |k: &str, d: f32| -> f32 {
                            std::env::var(k)
                                .ok()
                                .and_then(|v| v.parse().ok())
                                .unwrap_or(d)
                        };
                        let base = [
                            f("NFS4_FOG_R", 170.0),
                            f("NFS4_FOG_G", 176.0),
                            f("NFS4_FOG_B", 190.0),
                        ];
                        // The track INI already states the fog colour the artists
                        // chose; blending it towards the sky brightened it and cost
                        // 0.19 on uk_tunnel (22.52 -> 22.33 when used directly).
                        let w = std::env::var("NFS4_FOG_INI_W")
                            .ok()
                            .and_then(|v| v.parse::<f32>().ok())
                            .unwrap_or(1.0);
                        {
                            // NFS4_FOG_TINT="r,g,b": uk_tunnel's haze is bluer than the
                            // INI colour (its opening band reads 71,74,97 against our
                            // 65,67,73), and +25% blue takes the frame from 18.73 to 18.42.
                            let t: [f32; 3] = std::env::var("NFS4_FOG_TINT")
                                .ok()
                                .and_then(|v| {
                                    let q: Vec<f32> = v
                                        .split(',')
                                        .filter_map(|x| x.trim().parse().ok())
                                        .collect();
                                    (q.len() == 3).then(|| [q[0], q[1], q[2]])
                                })
                                .unwrap_or([1.0, 1.0, 1.0]);
                            [
                                (env.fog_color[0] as f32 * w + base[0] * (1.0 - w))
                                    * (1.0 / 255.0)
                                    * t[0],
                                (env.fog_color[1] as f32 * w + base[1] * (1.0 - w))
                                    * (1.0 / 255.0)
                                    * t[1],
                                (env.fog_color[2] as f32 * w + base[2] * (1.0 - w))
                                    * (1.0 / 255.0)
                                    * t[2],
                            ]
                        }
                    }
                },
                // Retail fog is slice-ranged: `[fog region N]` in TR.INI gives a
                // colour and density that interpolate between start/centre/end of
                // the camera's VRoad slice range.
                start: std::env::var("NFS4_FOG_START")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_else(|| {
                        if self.fog_start > 0.0 {
                            self.fog_start
                        } else {
                            slice_fog
                                .map(|f| f.density)
                                .unwrap_or(env.fog_density)
                                .max(0.0)
                        }
                    }),
                end: std::env::var("NFS4_FOG_END")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_else(|| {
                        if self.fog_end > 0.0 {
                            self.fog_end
                        } else {
                            // Denser slice fog shortens visibility, as in TR.INI.
                            let d = slice_fog.map(|f| f.density).unwrap_or(env.fog_density);
                            (2600.0 - d * 20.0).clamp(300.0, 4000.0)
                        }
                    }),
                mode: self.fog_mode,
                // TR.INI stores fog as a density (30/50/90); map it to the
                // exponential coefficient with a single 1/20000 unit conversion
                // unless the config states the coefficient explicitly.
                density: if self.fog_density > 0.0 {
                    self.fog_density
                } else {
                    let authored = slice_fog
                        .map(|s| s.density)
                        .unwrap_or(env.fog_density)
                        .max(0.0);
                    match self.fog_mode {
                        crate::scene::FogMode::Exp | crate::scene::FogMode::Exp2 => {
                            // The authored density plus the track's fog horizon and
                            // horizon radius reproduce the retail coefficient
                            // (sub_4CD4A0 / sub_4BFBB0); 30% on HILLS gives 1/1050.
                            // The retail coefficient is one over
                            // `end * 5 * (100 - density%)` (sub_4CD4A0 /
                            // sub_4BFBB0). A fog region overrides the track's
                            // density, so it gets its own coefficient from the same
                            // formula; otherwise the track's own density is used.
                            let mut e = env.clone();
                            e.fog_density = authored;
                            e.fog_coefficient()
                        }
                        crate::scene::FogMode::Linear => self.fog_density,
                    }
                },
            })
        } else {
            None
        };
        self.rvx.clear();
        if std::env::var("NFS4_FOG_DEBUG").is_ok() {
            log::info!(
                "fog: enabled={} gpu={} env={} val={:?}",
                self.fog_enabled,
                self.gpu_fog,
                self.env.is_some(),
                fog.as_ref().map(|f| (f.start, f.end, f.density))
            );
        }
        // Round 315: journal scene-common state snapshot (draws 100..=6988):
        // key2/3/4/6/7/10/13/14/15/21/37.  Applied before the engine's
        // explicit set_fog call so applying keys 14/15/21 cannot override the
        // renderer's fog with stale near/far values.  Journal-specific runtime
        // handles (keys 18/19/25) are oracle-only under NFS4_HILLS_JOURNAL_STATE.
        let hills_journal_state = std::env::var("NFS4_HILLS_JOURNAL_STATE").is_ok();
        for &(key, bits) in crate::retail_variant::SCENE_COMMON_STATES {
            self.thrash.set_state(key, bits);
        }
        if hills_journal_state {
            for &(key, bits) in crate::retail_variant::SCENE_JOURNAL_RUNTIME_STATES {
                self.thrash.set_state(key, bits);
            }
        }
        if self.gpu_fog {
            if let Some(f) = fog.take() {
                // TR.INI fog is stored as a density (30/50/90 in HILLS), which maps
                // to an exponential coefficient; 1/20000 converts the authored
                // value into 1/m.
                let mode = match f.mode {
                    crate::scene::FogMode::Linear => 1,
                    crate::scene::FogMode::Exp => 2,
                    crate::scene::FogMode::Exp2 => 3,
                };
                let mode = std::env::var("NFS4_FOG_MODE")
                    .ok()
                    .and_then(|v| v.parse::<u32>().ok())
                    .unwrap_or(mode);
                let density = std::env::var("NFS4_FOG_DENSITY")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(f.density);
                self.thrash.set_fog(mode, density, f.start, f.end, f.color);
            } else {
                self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            }
        } else {
            self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
        }
        let lighting = self.scene_lighting(tex_id_dbg, src_id_dbg);
        if let Some(view) = retail_view.as_ref() {
            self.scene.transform_into_retail(
                view,
                fog,
                lighting,
                self.camera.position,
                self.billboards_enabled,
                &mut self.rvx,
            );
        } else {
            self.scene.transform_into(
                &vp,
                lw,
                lh,
                fog,
                lighting,
                self.camera.position,
                self.billboards_enabled,
                &mut self.rvx,
            );
        }
        self.debug_apply_global_horizon_front_filter();
        self.update_default_sector_rule();
        self.debug_apply_static_frd_quad_backface_filter(lw, lh);
        // Round320: opt-in world-space scene triangle dump WITH UV/color so
        // journal mirror triangles can be attributed to engine world geometry
        // (camera fitting).  Only reads scene.vertices; no effect on rendering.
        if let Ok(path) = std::env::var("NFS4_RVX_WORLD_ATTR_DUMP") {
            use std::io::Write;
            if let Ok(mut file) = std::fs::File::create(&path) {
                let _ = writeln!(file, "# NFS4WORLDATTR1 lw={lw} lh={lh}");
                for (bi, batch) in self.scene.batches.iter().enumerate() {
                    let name = batch
                        .texture
                        .strip_prefix("tr:")
                        .and_then(|n| n.parse::<usize>().ok())
                        .and_then(|i| self.track_texture_names.get(i))
                        .map(|s| s.as_str())
                        .unwrap_or("");
                    for tri in batch.indices.as_chunks::<3>().0 {
                        let _ = write!(file, "{bi}\t{}\t{name}", batch.texture);
                        for &i in tri {
                            let v = &self.scene.vertices[i as usize];
                            let _ = write!(
                                file,
                                "\t{}\t{}\t{}\t{}\t{}\t{}",
                                v.position.x, v.position.y, v.position.z, v.uv[0], v.uv[1], v.color
                            );
                        }
                        let _ = writeln!(file);
                    }
                }
                log::info!("world attr dump: {path}");
            }
        }
        // Debug: dump the CPU-transformed scene triangles (screen-space Rvx +
        // world position) so draw-level alignment can be checked against the
        // memory journal's NFS4JSTR stream. Off unless NFS4_RVX_DUMP is set.
        if let Ok(path) = std::env::var("NFS4_RVX_DUMP") {
            use std::io::Write;
            if let Ok(mut file) = std::fs::File::create(&path) {
                let _ = writeln!(
                    file,
                    "# NFS4RVXD1 lw={lw} lh={lh} verts={} batches={}",
                    self.rvx.len(),
                    self.scene.batches.len()
                );
                for (bi, batch) in self.scene.batches.iter().enumerate() {
                    let name = batch
                        .texture
                        .strip_prefix("tr:")
                        .and_then(|n| n.parse::<usize>().ok())
                        .and_then(|i| self.track_texture_names.get(i))
                        .map(|s| s.as_str())
                        .unwrap_or("");
                    for tri in batch.indices.as_chunks::<3>().0 {
                        let _ = write!(
                            file,
                            "{bi}\t{}\t{name}\t{}\t{}\t{}\t{}",
                            batch.texture,
                            batch.lod,
                            batch.alpha_test as u8,
                            batch.overlay as u8,
                            batch.decal as u8
                        );
                        for &i in tri {
                            let r = self.rvx[i as usize];
                            let w = self.scene.vertices[i as usize].position;
                            let _ = write!(
                                file,
                                "\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.6}",
                                r.x, r.y, r.z, w.x, w.y, w.z
                            );
                        }
                        let _ = writeln!(file);
                    }
                }
                log::info!("rvx dump: {path}");
            }
        }
        // Retail's NFS4JSTR vertices are already clipped to the view frustum
        // (25,404/25,404 inside x∈[0,w], y∈[0,h], z∈[0,1)); the engine's CPU
        // stage previously handed raw clip-space to THRASH and relied on the
        // GPU, whose shader clamps z and cannot far-plane-clip. CPU clipping
        // is now the default; NFS4_NO_CPU_CLIP=1 restores the old path for A/B.
        let cpu_clip = std::env::var("NFS4_NO_CPU_CLIP").is_err();
        // Round539 debug-only clip-fan alternatives.  Default (both unset)
        // keeps the historical fan root at polygon index 0.  These only
        // affect convex clip polygons with >=4 vertices; triangles are
        // untouched.  `NFS4_CLIP_FAN_ROOT=3` tests the retail-observed root;
        // `NFS4_CLIP_FAN_LAST=1` fans from the last vertex.
        let clip_fan_last = std::env::var("NFS4_CLIP_FAN_LAST")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        let clip_fan_root: Option<usize> = std::env::var("NFS4_CLIP_FAN_ROOT")
            .ok()
            .and_then(|v| v.parse::<usize>().ok());
        // Optional debug scope for the fixed-root test (e.g. tr:151 for the
        // procedural ZR01 batch); unset means all textures.
        let clip_fan_root_tex = std::env::var("NFS4_CLIP_FAN_ROOT_TEX").ok();
        // Round545: retail sub_4584F0 reverse-start S-H polygon order plus
        // first-root tail-to-head fan is the DEFAULT.  Explicit
        // NFS4_CLIP_LEGACY_ORDER=1 is the rollback to the old forward order;
        // NFS4_CLIP_RETAIL_ORDER=1 remains compatible (and =0 explicitly
        // selects legacy).  The fan-root experiments below keep their old
        // meaning when no explicit retail-order env is given.
        let clip_retail_explicit = std::env::var("NFS4_CLIP_RETAIL_ORDER")
            .ok()
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"));
        let clip_legacy_order = std::env::var("NFS4_CLIP_LEGACY_ORDER")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        let clip_fan_experiment = clip_fan_last || clip_fan_root.is_some();
        let clip_retail_order = if clip_legacy_order {
            false
        } else if let Some(explicit) = clip_retail_explicit {
            explicit
        } else {
            !clip_fan_experiment
        };
        // Round579 debug-only: bypass CPU S-H clipping for eligible normal
        // static FRD quads and emit the raw four screen vertices in retail
        // drawquad order [a=v1,b=v0,c=v3,a,c,d=v2] => [a,b,c,a,c,d].
        let bypass_mode = std::env::var("NFS4_FRD_QUAD_BYPASS_CPU_CLIP").unwrap_or_default();
        let bypass_cpu_clip = bypass_mode == "1"
            || bypass_mode.eq_ignore_ascii_case("true")
            || bypass_mode.eq_ignore_ascii_case("all")
            || bypass_mode.eq_ignore_ascii_case("object4");
        let bypass_all_flags = bypass_mode.eq_ignore_ascii_case("all");
        let bypass_object4 = bypass_mode.eq_ignore_ascii_case("object4");
        let mut raw_quad_first: HashMap<(u32, u32, u32), (u32, u32, u32)> = HashMap::new();
        let mut raw_quad_second: std::collections::HashSet<(u32, u32, u32)> =
            std::collections::HashSet::new();
        if bypass_cpu_clip {
            for q in &self.static_frd_quad_debug {
                let b = q.vertex_base as usize;
                if b + 3 >= self.rvx.len() {
                    continue;
                }
                if bypass_object4 && !q.object_origin {
                    continue;
                }
                if !bypass_all_flags && !bypass_object4 {
                    if q.texflags & 0x8000 != 0 {
                        continue;
                    }
                    if self.rvx[b..b + 4]
                        .iter()
                        .any(|v| crate::scene::frd_quad_byte20_main(*v, lw, lh) != 0)
                    {
                        continue;
                    }
                }
                let (a, v0, c, d) = ((b + 1) as u32, b as u32, (b + 3) as u32, (b + 2) as u32);
                raw_quad_first.insert((a, v0, c), (d, a, c));
                raw_quad_second.insert((a, c, d));
            }
        }
        let mut bypass_quads = 0usize;
        let mut clipped_indices: Vec<Vec<u32>> = Vec::new();
        let mut clipped_sources: Vec<Vec<u32>> = Vec::new();
        if cpu_clip {
            let before_verts = self.rvx.len();
            let before_indices: usize = self.scene.batches.iter().map(|b| b.indices.len()).sum();
            clipped_indices.reserve(self.scene.batches.len());
            clipped_sources.reserve(self.scene.batches.len());
            for batch in &self.scene.batches {
                let mut idx = Vec::with_capacity(batch.indices.len());
                let mut src = Vec::with_capacity(batch.indices.len() / 3);
                // Round 663: retail's quad-list marking path drops a strip whose
                // first triangle is screen-space back-facing.  The tick451 v4
                // data proves it at q59: its centre quad (first triangle
                // +7.09e-10) emits both triangles, while its right edge strip
                // (first triangle -2.82e-9) is absent.  Drop the whole strip
                // (both triangles) when the first triangle's signed area <= 0.
                let mut skip_tri: Vec<bool> = Vec::new();
                if !self.frd_markings_active
                    && (batch.texture == retail_markings::EDGE_TEXTURE
                        || batch.texture == retail_markings::CENTER_TEXTURE)
                {
                    let ntri = batch.indices.len() / 3;
                    skip_tri = vec![false; ntri];
                    let mut g = 0usize;
                    while g + 1 < ntri {
                        let ia = batch.indices[g * 3] as usize;
                        let ib = batch.indices[g * 3 + 1] as usize;
                        let ic = batch.indices[g * 3 + 2] as usize;
                        if ia < self.rvx.len() && ib < self.rvx.len() && ic < self.rvx.len() {
                            let a = self.rvx[ia];
                            let b = self.rvx[ib];
                            let c = self.rvx[ic];
                            let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
                            if area <= 0.0 {
                                skip_tri[g] = true;
                                skip_tri[g + 1] = true;
                            }
                        }
                        g += 2;
                    }
                }
                for (tri_idx, tri) in batch.indices.as_chunks::<3>().0.iter().enumerate() {
                    if skip_tri.get(tri_idx).copied().unwrap_or(false) {
                        continue;
                    }
                    if bypass_cpu_clip {
                        if let Some(&(d, aa, cc)) = raw_quad_first.get(&(tri[0], tri[1], tri[2])) {
                            let (a, b, c) = (
                                self.rvx[tri[0] as usize],
                                self.rvx[tri[1] as usize],
                                self.rvx[tri[2] as usize],
                            );
                            let vd = self.rvx[d as usize];
                            let nb = self.rvx.len() as u32;
                            self.rvx.extend_from_slice(&[a, b, c, a, c, vd]);
                            idx.extend_from_slice(&[nb, nb + 1, nb + 2, nb + 3, nb + 4, nb + 5]);
                            src.push(tri_idx as u32);
                            src.push(tri_idx as u32 + 1);
                            let _ = (aa, cc);
                            bypass_quads += 1;
                            continue;
                        }
                        if raw_quad_second.contains(&(tri[0], tri[1], tri[2])) {
                            continue;
                        }
                    }
                    let a = self.rvx[tri[0] as usize];
                    let b = self.rvx[tri[1] as usize];
                    let c = self.rvx[tri[2] as usize];
                    // Round 329: tr:129/130 are the two opposite-winding
                    // coincident sign quads (SSBK/SSMX).  Retail's journal
                    // contains only the positive-screen-area winding at each
                    // site (draw 1633 area +199.8 SSBK @2013, draw1626
                    // +167.6 SSMX @1902); the culled twin otherwise wins the
                    // z-tie by ~3e-9.  Filter the twin here so both the actual
                    // draw and the clipped dump mirror retail.
                    // Round 371: raw128/129 are the next coincident sign pair;
                    // after the remap fix they are tr:132/133 (STBK/STR1,
                    // positive STR1 equals journal draw1600 exactly), so cull
                    // its negative-winding twin the same way.
                    if matches!(
                        batch.texture.as_str(),
                        "tr:129" | "tr:130" | "tr:132" | "tr:133"
                    ) {
                        let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
                        if area <= 0.0 {
                            continue;
                        }
                    }
                    let poly = if clip_retail_order {
                        crate::scene::clip_rvx_triangle_retail_order(&a, &b, &c, lw, lh)
                    } else {
                        crate::scene::clip_rvx_triangle(&a, &b, &c, lw, lh)
                    };
                    if poly.len() < 3 {
                        continue;
                    }
                    let base = self.rvx.len() as u32;
                    self.rvx.extend_from_slice(&poly);
                    let alternate_root = if poly.len() >= 4
                        && clip_fan_root_tex
                            .as_ref()
                            .map(|t| *t == batch.texture)
                            .unwrap_or(true)
                    {
                        if clip_fan_last {
                            Some(poly.len() - 1)
                        } else {
                            clip_fan_root.filter(|&r| r < poly.len())
                        }
                    } else {
                        None
                    };
                    if clip_retail_order {
                        // Retail keeps poly[0] as root and emits
                        // (0,n-2,n-1), (0,n-3,n-2), ... (0,1,2).  Emit the
                        // same indices inline without allocating a Vec per
                        // clipped triangle.
                        for k in (1..poly.len() - 1).rev() {
                            idx.extend_from_slice(&[base, base + k as u32, base + k as u32 + 1]);
                            src.push(tri_idx as u32);
                        }
                    } else if let Some(root) = alternate_root {
                        let n = poly.len();
                        for k in 0..n - 2 {
                            let a = base + root as u32;
                            let b = base + ((root + 1 + k) % n) as u32;
                            let c = base + ((root + 2 + k) % n) as u32;
                            idx.extend_from_slice(&[a, b, c]);
                            src.push(tri_idx as u32);
                        }
                    } else {
                        for k in 1..poly.len() - 1 {
                            idx.extend_from_slice(&[base, base + k as u32, base + k as u32 + 1]);
                            src.push(tri_idx as u32);
                        }
                    }
                }
                clipped_indices.push(idx);
                clipped_sources.push(src);
            }
            if let Ok(path) = std::env::var("NFS4_FRD_QUAD_PROVENANCE_FILE") {
                use std::io::Write;
                if let Ok(mut file) = std::fs::File::create(&path) {
                    let mut owner: HashMap<(u32, u32, u32), usize> = HashMap::new();
                    for (qi, q) in self.static_frd_quad_debug.iter().enumerate() {
                        let b = q.vertex_base;
                        owner.insert((b + 1, b, b + 3), qi);
                        owner.insert((b + 1, b + 3, b + 2), qi);
                    }
                    let _ = writeln!(file, "# R590FRDQPROV2 lw={lw} lh={lh}");
                    let _=writeln!(file,"batch_no	tex	texture	src_tri	qi	block	poly	chunk	raw_texflags	f0	f1	f2	f3	w1	exact	x0	y0	x1	y1	x2	y2	object_origin	object_idx	object_global	object_kind	object_chunk	obj_x	obj_y	obj_z	obj_nverts	obj_npolys	obj_record	raw_tex_index	poly_texture_raw");
                    for (bi, batch) in self.scene.batches.iter().enumerate() {
                        let name = self
                            .track_texture_names
                            .get(
                                batch
                                    .texture
                                    .strip_prefix("tr:")
                                    .and_then(|n| n.parse::<usize>().ok())
                                    .unwrap_or(usize::MAX),
                            )
                            .map(String::as_str)
                            .unwrap_or("");
                        for (ti, src) in clipped_sources[bi].iter().enumerate() {
                            let tri = &clipped_indices[bi][ti * 3..ti * 3 + 3];
                            let orig = &batch.indices[*src as usize * 3..*src as usize * 3 + 3];
                            let key = (orig[0], orig[1], orig[2]);
                            let qi = owner.get(&key).copied();
                            if let Some(qi) = qi {
                                let q = &self.static_frd_quad_debug[qi];
                                let b = q.vertex_base as usize;
                                let v0 = self.rvx[b];
                                let v1 = self.rvx[b + 1];
                                let v2 = self.rvx[b + 2];
                                let v3 = self.rvx[b + 3];
                                let f = [v0, v1, v2, v3]
                                    .map(|v| crate::scene::frd_quad_byte20_main(v, lw, lh));
                                let ex = crate::scene::frd_quad_exact_decision(
                                    [v0, v1, v2, v3],
                                    q.texflags,
                                    lw,
                                    lh,
                                    500.0,
                                    0,
                                )
                                .as_str();
                                let _=writeln!(file,"{bi}	{}	{name}	{src}	{qi}	{}	{}	{}	{}	{}	{}	{}	{}	{:.6}	{ex}	{:.6}	{:.6}	{:.6}	{:.6}	{:.6}	{:.6}	{}	{}	{}	{}	{}	{:.6}	{:.6}	{:.6}	{}	{}	{}	{}	{}",batch.texture,q.block_idx,q.polygon_idx,q.chunk,q.texflags,f[0],f[1],f[2],f[3],1.0/v1.rhw,self.rvx[tri[0] as usize].x,self.rvx[tri[0] as usize].y,self.rvx[tri[1] as usize].x,self.rvx[tri[1] as usize].y,self.rvx[tri[2] as usize].x,self.rvx[tri[2] as usize].y,q.object_origin as u8,q.object_idx.map(|v|v as i64).unwrap_or(-1),q.object_global as u8,q.object_kind,q.object_chunk.map(|v|v as i64).unwrap_or(-1),q.object_position[0],q.object_position[1],q.object_position[2],q.object_vertex_count,q.object_polygon_count,q.object_record_index,q.raw_texture_index,q.poly_texture_raw);
                            } else {
                                let _=writeln!(file,"{bi}	{}	{name}	{src}	-1	-1	-1	-1	-1	-1	-1	-1	-1	-1	NO_STATIC_QUAD_PROVENANCE	{:.6}	{:.6}	{:.6}	{:.6}	{:.6}	{:.6}	0	-1	0	-1	-1	{:.6}	{:.6}	{:.6}	-1	-1	-1	-1	-1",batch.texture,self.rvx[tri[0] as usize].x,self.rvx[tri[0] as usize].y,self.rvx[tri[1] as usize].x,self.rvx[tri[1] as usize].y,self.rvx[tri[2] as usize].x,self.rvx[tri[2] as usize].y,0.0,0.0,0.0);
                            }
                        }
                    }
                }
            }
            // Round590 debug-only JSONL sidecar (default off): one JSON object
            // per clipped triangle emitted by the TSV writer above, carrying
            // every StaticFrdQuadDebug field (serde names) plus the observed
            // triangle coordinates/byte20 flags. Object-origin rows expose
            // object_idx/object_global/object_position/... so SNGP instances
            // can be isolated per object, not just per raw texture.
            if let Ok(path) = std::env::var("NFS4_FRD_QUAD_PROVENANCE_JSONL") {
                use std::io::Write;
                if let Ok(mut file) = std::fs::File::create(&path) {
                    let mut owner: HashMap<(u32, u32, u32), usize> = HashMap::new();
                    for (qi, q) in self.static_frd_quad_debug.iter().enumerate() {
                        let b = q.vertex_base;
                        owner.insert((b + 1, b, b + 3), qi);
                        owner.insert((b + 1, b + 3, b + 2), qi);
                    }
                    let finite = |x: f32| -> serde_json::Value {
                        if x.is_finite() {
                            serde_json::Value::from(x)
                        } else {
                            serde_json::Value::Null
                        }
                    };
                    for (bi, batch) in self.scene.batches.iter().enumerate() {
                        let name = self
                            .track_texture_names
                            .get(
                                batch
                                    .texture
                                    .strip_prefix("tr:")
                                    .and_then(|n| n.parse::<usize>().ok())
                                    .unwrap_or(usize::MAX),
                            )
                            .map(String::as_str)
                            .unwrap_or("");
                        for (ti, src) in clipped_sources[bi].iter().enumerate() {
                            let tri = &clipped_indices[bi][ti * 3..ti * 3 + 3];
                            let orig = &batch.indices[*src as usize * 3..*src as usize * 3 + 3];
                            let key = (orig[0], orig[1], orig[2]);
                            let mut row = match owner.get(&key).copied() {
                                Some(qi) => {
                                    let q = &self.static_frd_quad_debug[qi];
                                    let b = q.vertex_base as usize;
                                    let v0 = self.rvx[b];
                                    let v1 = self.rvx[b + 1];
                                    let v2 = self.rvx[b + 2];
                                    let v3 = self.rvx[b + 3];
                                    let f = [v0, v1, v2, v3].map(|v| {
                                        crate::scene::frd_quad_byte20_main(v, lw, lh) as f32
                                    });
                                    let ex = crate::scene::frd_quad_exact_decision(
                                        [v0, v1, v2, v3],
                                        q.texflags,
                                        lw,
                                        lh,
                                        500.0,
                                        0,
                                    )
                                    .as_str();
                                    let mut row = serde_json::to_value(q)
                                        .unwrap_or_else(|_| serde_json::json!({}));
                                    if let Some(map) = row.as_object_mut() {
                                        map.insert("qi".into(), serde_json::Value::from(qi));
                                        for (k, fv) in ["f0", "f1", "f2", "f3"].iter().zip(f) {
                                            map.insert((*k).into(), finite(fv));
                                        }
                                        map.insert("w1".into(), finite(1.0 / v1.rhw));
                                        map.insert("exact".into(), serde_json::Value::from(ex));
                                    }
                                    row
                                }
                                None => serde_json::json!({
                                    "qi": -1i64,
                                    "exact": "NO_STATIC_QUAD_PROVENANCE"
                                }),
                            };
                            if let Some(map) = row.as_object_mut() {
                                map.insert("batch_no".into(), serde_json::Value::from(bi));
                                map.insert(
                                    "tex".into(),
                                    serde_json::Value::from(batch.texture.clone()),
                                );
                                map.insert("texture_name".into(), serde_json::Value::from(name));
                                map.insert("src_tri".into(), serde_json::Value::from(*src));
                                map.insert("x0".into(), finite(self.rvx[tri[0] as usize].x));
                                map.insert("y0".into(), finite(self.rvx[tri[0] as usize].y));
                                map.insert("x1".into(), finite(self.rvx[tri[1] as usize].x));
                                map.insert("y1".into(), finite(self.rvx[tri[1] as usize].y));
                                map.insert("x2".into(), finite(self.rvx[tri[2] as usize].x));
                                map.insert("y2".into(), finite(self.rvx[tri[2] as usize].y));
                            }
                            if let Ok(line) = serde_json::to_string(&row) {
                                let _ = writeln!(file, "{line}");
                            }
                        }
                    }
                }
            }
            if let Ok(path) = std::env::var("NFS4_FRD_HORIZON_META_FILE") {
                use std::io::Write;
                if let Ok(mut file) = std::fs::File::create(&path) {
                    for p in &self.global_horizon_polys_debug {
                        let tr: Vec<String> = p
                            .triangles
                            .iter()
                            .map(|t| format!("{},{}", t[0], t[1]))
                            .collect();
                        let _ = writeln!(
                            file,
                            "{}	{}	{}	{}",
                            p.object_idx,
                            p.polygon_idx,
                            p.vertex_base,
                            tr.join(";")
                        );
                    }
                }
            }
            if let Ok(path) = std::env::var("NFS4_FRD_QUAD_ORIG_VERTEX_FILE") {
                use std::io::Write;
                if let Ok(mut file) = std::fs::File::create(&path) {
                    let _ = writeln!(file, "# R581ORIGTRIV1");
                    for (bi, batch) in self.scene.batches.iter().enumerate() {
                        for src in clipped_sources[bi].iter() {
                            let o = &batch.indices[*src as usize * 3..*src as usize * 3 + 3];
                            let _ = writeln!(
                                file,
                                "{bi}	{}	{src}	{}	{}	{}",
                                batch.texture, o[0], o[1], o[2]
                            );
                        }
                    }
                }
            }
            if bypass_cpu_clip {
                log::info!("FRD quad CPU-clip bypass: {} raw static quads emitted as raw4 dual-tri (6 vertices each)", bypass_quads);
            }
            let after_indices: usize = clipped_indices.iter().map(|i| i.len()).sum();
            log::info!(
                "cpu clip: {before_verts} -> {} verts, {before_indices} -> {after_indices} indices",
                self.rvx.len()
            );
            // Optional post-clip triangle dump (same TSV shape as
            // NFS4_RVX_DUMP; world columns are 0 because clipped vertices can
            // be new points on edges).
            if let Ok(path) = std::env::var("NFS4_CLIPPED_RVX_DUMP") {
                use std::io::Write;
                if let Ok(mut file) = std::fs::File::create(&path) {
                    let source_col = std::env::var("NFS4_CLIPPED_RVX_SOURCE").is_ok();
                    let rhw_col = std::env::var("NFS4_CLIPPED_RVX_RHW").is_ok();
                    let _ = writeln!(
                        file,
                        "# NFS4RVXD1 lw={lw} lh={lh} verts={} batches={}",
                        self.rvx.len(),
                        self.scene.batches.len()
                    );
                    for (bi, batch) in self.scene.batches.iter().enumerate() {
                        let name = batch
                            .texture
                            .strip_prefix("tr:")
                            .and_then(|n| n.parse::<usize>().ok())
                            .and_then(|i| self.track_texture_names.get(i))
                            .map(|s| s.as_str())
                            .unwrap_or("");
                        for (tri, &src_tri) in clipped_indices[bi]
                            .as_chunks::<3>()
                            .0
                            .iter()
                            .zip(clipped_sources[bi].iter())
                        {
                            // Round 328: the SSBK/SSMX sign pair (tr:129/130) is two
                            // opposite-winding coincident quads.  The journal
                            // (and the Vulkan cull=1 backface cull) keeps only
                            // the positive-screen-area winding at each site; the
                            // dense comparator is z-only and would pick the culled
                            // twin by its 1e-9 lower z.  Round 371 extends the
                            // same rule to tr:132/133 (raw128/129 STBK/STR1).
                            if matches!(
                                batch.texture.as_str(),
                                "tr:129" | "tr:130" | "tr:132" | "tr:133"
                            ) {
                                let a = self.rvx[tri[0] as usize];
                                let b = self.rvx[tri[1] as usize];
                                let c = self.rvx[tri[2] as usize];
                                let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
                                if area <= 0.0 {
                                    continue;
                                }
                            }
                            let _ = write!(
                                file,
                                "{bi}\t{}\t{name}\t{}\t{}\t{}\t{}",
                                batch.texture,
                                batch.lod,
                                batch.alpha_test as u8,
                                batch.overlay as u8,
                                batch.decal as u8
                            );
                            for &i in tri {
                                let r = self.rvx[i as usize];
                                let _ =
                                    write!(file, "\t{:.6}\t{:.6}\t{:.6}\t0\t0\t0", r.x, r.y, r.z);
                            }
                            if source_col {
                                let _ = write!(file, "\t{src_tri}");
                            }
                            if rhw_col {
                                for &i in tri {
                                    let _ = write!(file, "\t{:.7}", self.rvx[i as usize].rhw);
                                }
                            }
                            let _ = writeln!(file);
                        }
                    }
                }
            }
        }
        self.thrash
            .set_state(nfs4_gfx::thrash::state::GAMMA, self.gamma);
        match self.alpha_test {
            Some((func, reference)) => self.thrash.set_alpha_test(func, reference),
            None => self.thrash.set_alpha_test(0, 0.0),
        }

        let first_vertex = self.thrash.upload_vertices(&self.rvx);
        log::debug!("vertices uploaded at {first_vertex}");

        let stats = std::env::var("NFS4_RENDER_STATS").is_ok();
        // Round 310 numeric state evidence: one JSON line per actually drawn
        // scene batch (key1/key106 read back from the driver, not predicted).
        // NFS4_HILLS_JOURNAL_STATE selects the HILLS pairfinal runtime-cache
        // slot mapping for key1; without it key1 carries this driver's own
        // texture handle.  See retail_variant.rs for the verified scope.
        let mut state_dump = std::env::var("NFS4_SCENE_STATE_DUMP")
            .ok()
            .and_then(|path| match std::fs::File::create(&path) {
                Ok(file) => Some(file),
                Err(e) => {
                    log::warn!("NFS4_SCENE_STATE_DUMP {path}: {e}");
                    None
                }
            });
        // Per-texture coverage: which sheets actually own the pixels. The tunnel
        // wall could not be identified by sampling colours (the pixel is batch
        // colour times lighting times fog), so this logs each batch by name and
        // distance instead (NFS4_BATCH_STATS).
        let batch_stats = std::env::var("NFS4_BATCH_STATS").is_ok();
        // Round531 debug-only track emission trace (default off): one JSONL row per batch reaching emit.
        let mut scene_batch_trace = std::env::var("NFS4_SCENE_BATCH_TRACE")
            .ok()
            .and_then(|path| match std::fs::File::create(&path) {
                Ok(f) => Some(f),
                Err(e) => {
                    log::warn!("NFS4_SCENE_BATCH_TRACE {path}: {e}");
                    None
                }
            });
        let mut scene_batch_trace_seq = 0usize;
        let mut drawn_batches = 0usize;
        let mut drawn_indices = 0usize;
        let no_scene = std::env::var_os("NFS4_NO_SCENE").is_some();
        // Round323: retail's two scene samplers are both linear
        // (mag/min FILTER_MODE state 7 is cache-only; DRIVER_AUDIT F17/F42).
        // The previous HUD pass leaves the point sampler selected on the
        // shared renderer; without this reset the first scene batches sampled
        // nearest-neighbour (and with max_lod=0).  Restore linear for scene.
        self.thrash.set_point_filter(false);
        // Round324 diagnostic: journal TRF2 drawings are back-to-front
        // (farthest z first; draws 1545..1623 -> 1675 -> 1699 -> 1701/1702).
        // The engine groups TRF2 by FRD buckets and submitted the nearest
        // cluster (draw239 z0.969) before the far cluster (draw242 z0.990),
        // so depth write of the near quad prevented the far leaf behind it
        // from ever being composited under the fractional-alpha edges.
        let mut scene_order: Vec<usize> = (0..self.scene.batches.len()).collect();
        let mut retail_props_sorted = false;
        // Round 734: when the retail props phase was rebuilt, this holds the
        // props batch list (the tail of `scene_order`) so that the draw loop
        // can emit their *records* in one global view-z order instead of
        // batch by batch.
        let mut props_phase: Option<Vec<usize>> = None;
        let props_for_phase: Vec<usize>;
        // Round 737: the block table order of the current sector's
        // `nbdData` walk (R700).  Used as the intra-bucket insertion order
        // of retail's depth-bucketed records below.
        let mut retail_block_order: Vec<u16> = Vec::new();
        // Round 700: retail `sub_437770` walks `block[current_sector].nbdData`
        // in table order (view0 pass) and `sub_434690` emits each block's
        // geometry grouped by texture, followed by the block's chunk-6 marking
        // rows (centre quad then edge quads).  The old engine grouped the whole
        // track by texture, so a block's markings came after every block's
        // road surfaces.  Rebuild the per-frame order from the already
        // evaluated sector rule (candidate table order + view0 pass) and the
        // block provenance carried by the static batches; nothing here uses
        // the captured oracle draw numbers.
        if self.frd_markings_active
            && self.sector_rule_outcome.is_some()
            && std::env::var_os("NFS4_PURE_BATCH_ORDER").is_none()
        {
            let cam = self.camera.position;
            let nearest = self
                .vroad_pts
                .iter()
                .enumerate()
                .map(|(i, v)| (i, (*v - cam).length_squared()))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((node, _)) = nearest {
                let sector = (node >> 3) as u16;
                if let Some(cands) = self.sector_rule_neighbours.get(sector as usize) {
                    let outcome = self.sector_rule_outcome.as_ref().unwrap();
                    let block_order: Vec<u16> = cands
                        .iter()
                        .map(|nb| nb.block)
                        .filter(|b| outcome.view0_pass.binary_search(b).is_ok())
                        .collect();
                    retail_block_order = block_order.clone();
                    let mut mark_q: std::collections::HashMap<u32, (u16, u16)> =
                        std::collections::HashMap::new();
                    for q in &self.static_frd_quad_debug {
                        if q.chunk == 6 {
                            for k in 0..4 {
                                mark_q.insert(q.vertex_base + k, (q.block_idx, q.polygon_idx));
                            }
                        }
                    }
                    let is_mark = |bi: usize| -> bool {
                        matches!(self.scene.batches[bi].texture.as_str(), "slot1" | "slot7")
                    };
                    let batch_block = |bi: usize| -> Option<u16> {
                        let first = *self.scene.batches[bi].indices.first()?;
                        if let Some(&(bl, _)) = mark_q.get(&first) {
                            return Some(bl);
                        }
                        let src = self.scene.static_poly_sources.get(first as usize)?;
                        (src.0 != u16::MAX).then_some(src.0)
                    };
                    let n = self.scene.batches.len();
                    let mut placed = vec![false; n];
                    let mut ordered: Vec<usize> = Vec::with_capacity(n);
                    for &bl in &block_order {
                        // Block static geometry, texture index ascending.
                        // Round 702: `sub_523520` puts the cutout-alpha
                        // records (`material[8]&4`, i.e. `alpha_test`) into
                        // the depth buckets, not the per-block opaque list;
                        // they are drawn later by the frame's final
                        // `sub_510C50(1)` walk (see props phase below).
                        let mut st: Vec<usize> = (0..n)
                            .filter(|&i| {
                                !placed[i]
                                    && !is_mark(i)
                                    && !self.scene.batches[i].alpha_test
                                    && batch_block(i) == Some(bl)
                            })
                            .collect();
                        st.sort_by_key(|&i| {
                            self.scene.batches[i]
                                .texture
                                .strip_prefix("tr:")
                                .and_then(|t| t.parse::<u32>().ok())
                                .unwrap_or(u32::MAX)
                        });
                        for i in st {
                            placed[i] = true;
                            ordered.push(i);
                        }
                        // Chunk-6 marking rows: centre then edge per VRoad row.
                        let mut mk: Vec<usize> = (0..n)
                            .filter(|&i| !placed[i] && is_mark(i) && batch_block(i) == Some(bl))
                            .collect();
                        mk.sort_by_key(|&i| {
                            let first = self.scene.batches[i].indices.first().copied().unwrap_or(0);
                            mark_q.get(&first).map(|q| q.1).unwrap_or(0)
                        });
                        for i in mk {
                            placed[i] = true;
                            ordered.push(i);
                        }
                    }
                    // Round 702: retail `sub_437770` does NOT draw cutout
                    // alpha records inside a block.  `sub_434690` (chunk
                    // polygons) and `sub_436A20` (XObj records) only append
                    // 64-byte records to linked lists; `sub_435A30` flushes
                    // the opaque (material flags&4 == 0) list per block, and
                    // after all blocks `sub_510C50(1)` merges the 4000
                    // view-z buckets (`sub_523520`: bucket =
                    // clamp(int((avg_view_z - a2 + 6)*8), 0, 3999), a2 = 0 /
                    // 10 / 6 / 0 for the chunk lists (v50,10) / (v50+1,7) /
                    // 8 / 9) and walks them from bucket 3999 down to 0 --
                    // farthest first, insertion order inside a bucket.
                    // The cutout set (alpha_test after the Round-702 FSH
                    // palette predicate) is exactly the oracle props set;
                    // the two global kind-1 horizon objects (GRB1 32 tris /
                    // GRD1 10 tris) are appended to the same depth-list tail
                    // by the two `sub_436A20(&dword_64F194 / &dword_64F19C)`
                    // calls at the end of `sub_437770`.
                    {
                        let cam = self.camera.position;
                        let fwd = self.camera.forward();
                        let mut horizon: std::collections::HashSet<u32> =
                            std::collections::HashSet::new();
                        for p in &self.global_horizon_polys_debug {
                            horizon.insert(p.vertex_base);
                            for t in &p.triangles {
                                for &v in t {
                                    horizon.insert(v);
                                }
                            }
                        }
                        // Precompute the three sort keys once; the old code
                        // rebuilt the deduplicated index set and averaged
                        // every batch inside each `sort_by` comparison.
                        let horizon_flags: Vec<bool> = (0..n)
                            .map(|bi| {
                                self.scene.batches[bi]
                                    .indices
                                    .iter()
                                    .any(|i| horizon.contains(i))
                            })
                            .collect();
                        let prop_flags: Vec<bool> = (0..n)
                            .map(|bi| self.scene.batches[bi].alpha_test || horizon_flags[bi])
                            .collect();
                        let avg_depth = |bi: usize| -> f32 {
                            let b = &self.scene.batches[bi];
                            let mut sum = 0.0f64;
                            let mut cnt = 0usize;
                            let mut seen: std::collections::HashSet<u32> =
                                std::collections::HashSet::new();
                            for &i in &b.indices {
                                if !seen.insert(i) {
                                    continue;
                                }
                                if let Some(v) = self.scene.vertices.get(i as usize) {
                                    // Round 702: the retail bucket uses the
                                    // view-space z of the record's 4 vertices.
                                    // Horizon batches also hold polygons behind
                                    // the camera (negative z): exclude those
                                    // from the batch-level representative depth
                                    // (they are clipped away anyway and their
                                    // retail bucket would be 0 = drawn last).
                                    let d = (v.position - cam).dot(fwd);
                                    if d > 0.0 {
                                        sum += d as f64;
                                        cnt += 1;
                                    }
                                }
                            }
                            if cnt == 0 {
                                0.0
                            } else {
                                (sum / cnt as f64) as f32
                            }
                        };
                        let prop_depths: Vec<f32> = (0..n)
                            .map(|bi| {
                                if prop_flags[bi] || !self.scene.batches[bi].indices.is_empty() {
                                    avg_depth(bi)
                                } else {
                                    0.0
                                }
                            })
                            .collect();
                        // Round719: retail appends the XObj records
                        // (`block.objects` polygons, which carry no block
                        // provenance here) to the same depth-bucket lists as
                        // the chunk props (`sub_436A20` -> `sub_510C50(1)`),
                        // so the no-provenance leftovers must take part in
                        // the 3999->0 depth walk instead of being appended at
                        // the end.  At tick451 there are 6 non-empty leftovers;
                        // drawing the 18-index SNGP XObj batch near its oracle
                        // slot fixes (1907,896)/(1908,896) without any pixel
                        // tuning (the covering quad is then drawn before
                        // ev202/ev782 as in the RDC event stream).
                        let mut props: Vec<usize> = (0..n)
                            .filter(|&i| {
                                !placed[i]
                                    && (prop_flags[i] || !self.scene.batches[i].indices.is_empty())
                            })
                            .collect();
                        // `sub_523810` walks the depth buckets from 3999 -> 0
                        // (farthest first); equal buckets keep insertion
                        // order (stable sort; `props` is in batch order).
                        let keep_record_order =
                            std::env::var_os("NFS4_PROPS_RECORD_ORDER").is_some();
                        if !keep_record_order {
                            props.sort_by(|&a, &b| {
                                // The two global kind-1 horizon objects are
                                // appended to the depth-list tail by the last
                                // `sub_436A20(&dword_64F194 / &dword_64F19C)`
                                // calls of sub_437770, i.e. they are the LAST
                                // records pushed into the depth buckets; their
                                // (long) polygons clamp to bucket 3999, so they
                                // come first in the 3999->0 walk (oracle od294
                                // GRB1 32, od295 GRD1 10).  A whole-batch
                                // average would drown them in the horizon's
                                // behind-camera polygons, so pin them ahead of
                                // the per-bucket props.
                                horizon_flags[b].cmp(&horizon_flags[a]).then_with(|| {
                                    prop_depths[b]
                                        .partial_cmp(&prop_depths[a])
                                        .unwrap_or(std::cmp::Ordering::Equal)
                                })
                            });
                        }
                        props_for_phase = props.clone();
                        for i in props {
                            if !placed[i] {
                                placed[i] = true;
                                ordered.push(i);
                            }
                        }
                        retail_props_sorted = true;
                    }
                    ordered.extend((0..n).filter(|&i| !placed[i]));
                    if ordered.len() == n {
                        scene_order = ordered;
                        props_phase = Some(props_for_phase);
                    }
                }
            }
        }
        if !retail_props_sorted {
            let cam = self.camera.position;
            let fwd = self.camera.forward();
            let depth = |bi: usize| (self.scene.batches[bi].center - cam).dot(fwd);
            // Round 700: `scene_order` is now a permutation, so the TRF2
            // reorder must write at list positions (not batch indices) and
            // sort the batch indices themselves by depth.
            let trf_slots: Vec<usize> = scene_order
                .iter()
                .enumerate()
                .filter(|(_, &i)| self.scene.batches[i].texture == "tr:145")
                .map(|(pos, _)| pos)
                .collect();
            if trf_slots.len() > 1 {
                let mut sorted: Vec<usize> = trf_slots.iter().map(|&p| scene_order[p]).collect();
                sorted.sort_by(|&a, &b| {
                    depth(b)
                        .partial_cmp(&depth(a))
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
                for (slot, newbi) in trf_slots.into_iter().zip(sorted) {
                    scene_order[slot] = newbi;
                }
            }
            // Round328: journal submits INF2 (slot114, handles70 etc) after
            // the overlapping road/prop layers.  Examples from the journal
            // cover lists: pixel(1684,954) has GRB1 -> LMP1(1663) -> INF2
            // (1674); pixel(1733,943) has GRB1/RN05/SN05 -> INF2(1657).
            // Engine's texture-index order draws INF2 early (handle70 before
            // handle71/66 etc.), and INF2 state53 has Z_WRITE=1; its
            // alpha=0 texels therefore write depth and hide layers that
            // retail had already composited behind them.  INF2 must run after
            // the other scene batches.  (Round327's skip-INF2/skip-depth
            // diagnostic made the pixel match oracle but lost INF2's own
            // clutter elsewhere; this ordering keeps INF2 content and also
            // matches oracle.)  Only INF2 slots are moved; relative order of
            // every other batch (including the TRF2 depth sort above) stays.
            let is_inf2 = |bi: usize| -> bool {
                self.scene.batches[bi]
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i))
                    .map(|n| n == "INF2")
                    .unwrap_or(false)
            };
            let inf_count = scene_order.iter().filter(|&&bi| is_inf2(bi)).count();
            if inf_count > 0 {
                let mut rest: Vec<usize> = scene_order
                    .iter()
                    .copied()
                    .filter(|&bi| !is_inf2(bi))
                    .collect();
                rest.extend(scene_order.iter().copied().filter(|&bi| is_inf2(bi)));
                scene_order = rest;
                log::info!("Round328 moved {} INF2 batches to end", inf_count);
            }
        }
        // Round 734: retail `sub_510C50(1)` walks ONE view-z bucket list at
        // the end of the frame (sub_523520 inserts each record separately), so
        // records of different batches interleave by depth.  The engine sorted
        // whole batches by their average depth and, after the in-batch fix
        // above, still drew e.g. TRE2 batch 395 (card depth 328) before TRF2
        // batch 396 (card depth 343.5) where the oracle RDC event stream has
        // ev706 (396) before ev714 (395).  Build the props phase as a flat
        // record list sorted farthest-first by mean view depth, with the
        // original batch/record order as the stable tie-break (bucket ties).
        let mut draw_items: Vec<(usize, Option<(usize, usize)>)> =
            Vec::with_capacity(scene_order.len());
        if let Some(props) = props_phase.as_ref() {
            let prop_set: std::collections::HashSet<usize> = props.iter().copied().collect();
            for &b in &scene_order {
                if !prop_set.contains(&b) {
                    draw_items.push((b, None));
                }
            }
            // Round 737: retail `sub_523520` (tick640 path, dword_8287C8 != 0)
            // does NOT sort by the exact mean view depth.  It appends every
            // cutout record to one of 4000 depth buckets by
            //   bucket = round((mean_w - a2 + 6.0) * 8.0), clamped 0..=3999,
            // where mean_w is the mean of 1/rhw over the record's original
            // 3/4 corners and a2 depends on the chunk list the record came
            // from (`sub_435080` calls `sub_523520` with a2 = 0, 10, 6, 0 for
            // the (v50,10) / (v50+1,7) / 8 / 9 lists).  `sub_523810` then
            // walks the buckets 3999 -> 0, FIFO within a bucket.  Round 739:
            // `sub_435A30` only clears the 256 alpha buckets (`5234E0(0)`),
            // never the 4000 depth buckets, so a record inserted by an earlier
            // block stays ahead of any later block in the same bucket.  A tie
            // therefore keeps (block-table order, then the per-block list call
            // order above 0,1,3,2, then chunk call order, polygon order).
            // The old exact-depth sort put e.g. INF2 quadA (a2=10, mean_w
            // 102.56 -> bucket 788) before LMP1 (a2=0, 99.77 -> 846) where
            // the oracle has LMP1 first.
            let block_rank: std::collections::HashMap<u16, u32> = retail_block_order
                .iter()
                .enumerate()
                .map(|(i, &bl)| (bl, i as u32))
                .collect();
            let mut records: Vec<(usize, usize, usize, usize, f32, i32, u8, u32, u8, u8)> =
                Vec::new();
            for (insert, &b) in props.iter().enumerate() {
                let idx = if cpu_clip {
                    &clipped_indices[b]
                } else {
                    &self.scene.batches[b].indices
                };
                let src = if cpu_clip {
                    Some(clipped_sources[b].as_slice())
                } else {
                    None
                };
                for (lo, hi, depth) in cutout_records(idx, &self.rvx, src) {
                    // Recover the record's original (un-clipped) vertex set:
                    // the retail record stores pointers to the source polygon's
                    // 4 corners (or 3 for a triangle), and `sub_523520` averages
                    // those, not the clipped triangle fan.
                    let mut orig: Vec<u32> = Vec::new();
                    for t in lo..hi {
                        let s = if cpu_clip {
                            clipped_sources[b].get(t).copied().unwrap_or(t as u32)
                        } else {
                            t as u32
                        };
                        let base = s as usize * 3;
                        if let Some(tri) = self.scene.batches[b].indices.get(base..base + 3) {
                            for &vi in tri {
                                if !orig.contains(&vi) {
                                    orig.push(vi);
                                }
                            }
                        }
                    }
                    let mean_w: f32 = {
                        let mut sum = 0.0f64;
                        let mut n = 0usize;
                        for &vi in &orig {
                            if let Some(v) = self.rvx.get(vi as usize) {
                                if v.rhw > 0.0 {
                                    sum += (1.0f32 / v.rhw) as f64;
                                    n += 1;
                                }
                            }
                        }
                        if n == 0 {
                            0.0
                        } else {
                            let m = match n {
                                4 => sum * 0.25,
                                3 => sum / 3.0,
                                _ => sum / n as f64,
                            };
                            m as f32
                        }
                    };
                    let (blk, chunk) = orig
                        .first()
                        .and_then(|&vi| self.scene.static_poly_sources.get(vi as usize))
                        .copied()
                        .unwrap_or((u16::MAX, 0));
                    let (layer, is_obj, block) = if blk != u16::MAX {
                        (chunk, 0u8, Some(blk))
                    } else {
                        // Round 737 object provenance: the chunk byte of an
                        // object vertex carries retail's list layer (7..10 for
                        // block objects, 9 for the global object arrays).
                        (chunk, 1u8, self.scene.batches[b].object_block_idx)
                    };
                    let (slot_rank, a2) = retail_layer_class(layer);
                    let bucket = retail_depth_bucket(mean_w, a2);
                    records.push((
                        insert,
                        b,
                        lo,
                        hi,
                        depth,
                        bucket,
                        slot_rank,
                        block
                            .map(|x| block_rank.get(&x).copied().unwrap_or(u32::MAX))
                            .unwrap_or(u32::MAX),
                        layer,
                        is_obj,
                    ));
                }
            }
            let keep_record_order = std::env::var_os("NFS4_PROPS_RECORD_ORDER").is_some();
            if !keep_record_order {
                records.sort_by(|a, b| {
                    b.5.cmp(&a.5) // bucket desc (3999 -> 0)
                        .then_with(|| a.7.cmp(&b.7)) // block table order: the z buckets persist across blocks
                        .then_with(|| a.6.cmp(&b.6)) // list call order (0,1,3,2) within the block
                        .then_with(|| a.8.cmp(&b.8)) // chunk call order
                        .then_with(|| a.9.cmp(&b.9)) // static before object
                        .then_with(|| a.0.cmp(&b.0)) // record emission order
                });
            }
            for (_, b, lo, hi, ..) in records {
                draw_items.push((b, Some((lo, hi))));
            }
        } else {
            for &b in &scene_order {
                draw_items.push((b, None));
            }
        }
        for &(batch_no, record_slice) in &draw_items {
            let batch = &self.scene.batches[batch_no];
            if no_scene {
                break;
            }
            // Round 703: retail `sub_434690` tick-driven texture animation
            // (dword_853B5C = the 64 Hz sim clock; Frozen at the captured tick
            // for debug renders).  At tick 451 the HILLS flag polygons resolve
            // to frame 0 = FLG1 (content 59), which is what the tick-451 oracle
            // actually samples (RDC image 1036).  The old static FLG3 content
            // was only the pairfinal-tick frame hardcoded at load time.
            let anim_key: Option<String> = batch
                .anim
                .map(|a| format!("tr:{}", a.content_at(self.sim_clock.ticks())));
            let tex_key: &str = anim_key.as_deref().unwrap_or(&batch.texture);
            // Debug: NFS4_SKIP_TEX=<substr> skips matching scene batches
            // (asset name resolved through track_texture_names when tr:NNN).
            let skip = std::env::var("NFS4_SKIP_TEX").ok();
            let only = std::env::var("NFS4_ONLY_TEX").ok();
            if skip.is_some() || only.is_some() {
                let name = tex_key
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i))
                    .map(|s| s.as_str())
                    .unwrap_or(tex_key);
                if let Some(skip) = &skip {
                    if skip.split(',').any(|s| !s.is_empty() && name.contains(s)) {
                        continue;
                    }
                }
                if let Some(only) = &only {
                    if !only.split(',').any(|s| !s.is_empty() && name.contains(s)) {
                        continue;
                    }
                }
            }
            let dist = (batch.center - self.camera.position).length();
            if let (Ok(nd), Ok(ns)) = (
                std::env::var("NFS4_NEAR_DIST"),
                std::env::var("NFS4_NEAR_TEX"),
            ) {
                if dist < nd.parse::<f32>().unwrap_or(0.0) {
                    let name = batch
                        .texture
                        .strip_prefix("tr:")
                        .and_then(|n| n.parse::<usize>().ok())
                        .and_then(|i| self.track_texture_names.get(i))
                        .map(|s| s.as_str())
                        .unwrap_or(batch.texture.as_str());
                    if ns.split(',').any(|s| !s.is_empty() && name.contains(s)) {
                        continue;
                    }
                }
            }
            if std::env::var("NFS4_TREE_DEBUG").is_ok() {
                if let Some(name) = batch
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i))
                {
                    if name.starts_with("TRE")
                        || name.starts_with("TRB")
                        || name.starts_with("TRF")
                        || name.starts_with("GLB")
                        || name.starts_with("CLB")
                        || name.starts_with("WOOD")
                    {
                        log::info!(
                            "batch {batch_no} {name} dist {dist:.1} cull {} lod {}",
                            self.cull_distance > 0.0 && dist > self.cull_distance,
                            batch.lod
                        );
                    }
                }
            }
            if self.cull_distance > 0.0 && dist > self.cull_distance && !batch.no_cull {
                continue;
            }
            if batch_stats && dist < 120.0 {
                if let Some(name) = batch
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i))
                {
                    log::info!(
                        "close batch {name} dist {dist:.0} idx {}",
                        batch.indices.len()
                    );
                }
            }
            if std::env::var("NFS4_NO_BACKDROP").is_ok()
                && self.is_backdrop(&batch.texture)
                && !batch.object_billboard
            {
                continue;
            }
            if self.lod_far > 0.0 && !self.max_detail {
                // Hard switch at lod_far: chunk-2 below the threshold, chunk-4
                // above, so the two detail layers never overlap.
                match batch.lod {
                    1 if dist < self.lod_far => continue,
                    2 if dist >= self.lod_far => continue,
                    _ => {}
                }
            }
            // Round740: retail sets no THRASH state-24 NDC depth bias for
            // the road-marking batches in the tick640 capture.  The oracle
            // push-constant `depthBiasRaw` is 0 for ev600 (ZR05, 12 indices,
            // chunk 4 / block 135) and its post-draw sample depths equal the
            // unbiased interpolation of the oracle VB rows 8682..8693
            // bit-for-bit.  The old `if batch.decal { 12.0/32768.0 }` was a
            // z-fighting heuristic from before the markings had their
            // geometric lift; it raised ZR05's depth by 0.0003662 and made
            // ev976's MSAA sample s5 pass (4 px: 1938/1939/1959,942 and
            // 1937,945).  Keep state 24 explicitly at 0 so a stale value
            // from an earlier batch can never leak into a scene draw.
            self.thrash
                .set_state(nfs4_gfx::thrash::state::DEPTH_BIAS, 0.0);
            // Round376: retail frame1455's RDC initial-content UBO ring
            // (device memory resource 404) has one 256-byte record per draw
            // (vkCmdBindDescriptorSets dynamicOffset = drawseq*256).  All
            // 7404 records have flags in {0x24,0x04}: fragment-flags bit1
            // (ALPHA_TEST_ENABLE, retail sub_10034C30 from byte_11095ACC) is
            // zero, alpha_ref (offset 0x28) is 0 and alpha_func (0x2c) is 0.
            // The journal agrees: baseline alpha_test=false and no SetState
            // 36/64 events.  Therefore scene batches must not inject the old
            // Round325/330 per-material alpha-test compensation (state36=89 /
            // state64=6 for STR/LMP/FNC/SGN/FLG/PLT/BAN/IGAT).  Alpha test is
            // owned solely by the THRASH state 36/64 path; in this frame it
            // stays disabled, so leave the captured zero func/ref default.
            // A config-level `render.alpha_test` is still honoured: when it is
            // set, do not stomp its state on every batch.
            if self.alpha_test.is_none() {
                self.thrash.set_alpha_test(0, 0.0);
            }
            let tex = if tex_id_dbg || src_id_dbg {
                None
            } else {
                self.textures.get(tex_key).copied()
            };
            self.thrash.set_texture(tex);
            // Round 315: per-batch scene state from journal state class:
            // key104 (blend preset), key106 (Z_WRITE_ENABLE) and key1
            // (TEXTURE_HANDLE; HILLS journal mapping opt-in only).
            let mapped_slot =
                apply_scene_batch_state(&mut self.thrash, tex_key, tex, hills_journal_state);
            write_scene_state_dump(
                &mut state_dump,
                &self.thrash,
                batch_no as i64,
                tex_key,
                "scene",
                -1,
                mapped_slot,
            );

            let tint = if src_id_dbg {
                [1.0; 4]
            } else if batch.overlay {
                [1.0, 1.0, 1.0, 0.55]
            } else {
                self.batch_tint(tex_key)
            };
            let full_indices: &[u32] = if cpu_clip {
                &clipped_indices[batch_no]
            } else {
                &batch.indices
            };
            let raw_indices: &[u32] = match record_slice {
                Some((lo, hi)) => &full_indices[lo * 3..hi * 3],
                None => full_indices,
            };
            // Round 734: retail `sub_523520` buckets each cutout-alpha *record*
            // (one source polygon; a quad is a pair of source triangles) by
            // its view-z `clamp(int((avg_view_z - a2 + 6) * 8), 0, 3999)` and
            // walks the buckets 3999 -> 0 (farthest first).  The engine only
            // sorted whole batches by their average depth, so a batch that
            // carries several cards at different depths was left in source
            // order.  At tick640 TRE2 batch 2197 the cards are stored
            // [near, far, mid] while the oracle RDC stream is [far, mid,
            // near] (ev772 12 idx then ev776 6 idx): the near card's depth
            // write then blocked the far cards behind it (1,203 px of tree
            // edges went missing).  Re-sort the records of cutout-alpha
            // batches by mean 1/rhw (= view depth), stably, farthest first.
            let cutout_sorted: Option<Vec<u32>> = if batch.alpha_test {
                let sources = if cpu_clip {
                    Some(clipped_sources[batch_no].as_slice())
                } else {
                    None
                };
                sort_cutout_records(raw_indices, &self.rvx, sources)
            } else {
                None
            };
            let indices: &[u32] = cutout_sorted.as_deref().unwrap_or(raw_indices);
            if let Some(out) = scene_batch_trace.as_mut() {
                use std::hash::{Hash, Hasher};
                use std::io::Write;
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                for k in [
                    1u32, 2, 3, 4, 6, 7, 10, 13, 14, 15, 18, 19, 21, 25, 37, 46, 104, 106,
                ] {
                    self.thrash.get_state(k).hash(&mut hasher);
                }
                self.thrash.state.depth_test.hash(&mut hasher);
                self.thrash.state.depth_write.hash(&mut hasher);
                self.thrash.state.alpha_blend.hash(&mut hasher);
                self.thrash.state.cull.hash(&mut hasher);
                self.thrash.state.blend_mode.hash(&mut hasher);
                self.thrash.state.zfunc.hash(&mut hasher);
                self.thrash.state.depth_bias_enable.hash(&mut hasher);
                self.thrash.state.alpha_test.hash(&mut hasher);
                let vmin = batch.indices.iter().copied().min().unwrap_or(0);
                let vmax = batch.indices.iter().copied().max().unwrap_or(0);
                let radius = batch
                    .indices
                    .iter()
                    .map(|&i| (self.scene.vertices[i as usize].position - batch.center).length())
                    .fold(0.0f32, f32::max);
                let texture_name = tex_key
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i))
                    .map(|s| s.as_str())
                    .unwrap_or(tex_key);
                let _ = writeln!(
                    out,
                    r#"{{"pass_seq":{},"drawn_seq_before":{},"batch_no":{},"texture":{:?},"texture_name":{:?},"tex_handle":{},"orig_indices":{},"orig_tris":{},"vmin":{},"vmax":{},"clipped_indices":{},"clipped_tris":{},"clipped_sources":{},"center":[{:.6},{:.6},{:.6}],"dist":{:.6},"radius":{:.6},"decal":{},"alpha_test":{},"no_cull":{},"object_billboard":{},"lod":{},"overlay":{},"is_backdrop":{},"mapped_slot":{},"state_hash":{}}}"#,
                    scene_batch_trace_seq,
                    drawn_batches,
                    batch_no,
                    tex_key,
                    texture_name,
                    tex.map(|t| t.0).unwrap_or(u32::MAX),
                    batch.indices.len(),
                    batch.indices.len() / 3,
                    vmin,
                    vmax,
                    indices.len(),
                    indices.len() / 3,
                    if cpu_clip {
                        clipped_sources[batch_no].len()
                    } else {
                        batch.indices.len() / 3
                    },
                    batch.center.x,
                    batch.center.y,
                    batch.center.z,
                    dist,
                    radius,
                    batch.decal,
                    batch.alpha_test,
                    batch.no_cull,
                    batch.object_billboard,
                    batch.lod,
                    batch.overlay,
                    self.is_backdrop(&batch.texture),
                    mapped_slot.map(i64::from).unwrap_or(-1),
                    hasher.finish()
                );
                scene_batch_trace_seq += 1;
            }
            self.thrash.draw_indices(first_vertex, indices, tint)?;
            drawn_batches += 1;
            drawn_indices += indices.len();
            log::debug!(
                "batch {} drawn ({} indices)",
                batch.texture,
                batch.indices.len()
            );
        }

        if stats {
            log::info!(
                "render stats: {drawn_batches} batches, {drawn_indices} indices ({} verts uploaded)",
                self.rvx.len()
            );
            let mut by_lod: std::collections::BTreeMap<u8, (usize, usize)> = Default::default();
            for batch in &self.scene.batches {
                let e = by_lod.entry(batch.lod).or_default();
                e.0 += 1;
                e.1 += batch.indices.len();
            }
            log::info!("render batches by lod: {by_lod:?}");
        }

        if let Ok(spec) = std::env::var("NFS4_PROBE") {
            if !self.probe_done {
                self.probe_done = true;
                let parts: Vec<f32> = spec
                    .split(',')
                    .filter_map(|v| v.trim().parse::<f32>().ok())
                    .collect();
                if parts.len() >= 2 {
                    self.probe_screen(&vp, lw, lh, parts[0], parts[1]);
                }
            }
        }

        if !self.skid_marks.is_empty() {
            self.thrash.state.depth_test = true;
            self.thrash.set_texture(None);
            let mut rvx = Vec::with_capacity(self.skid_marks.len() * 4);
            let now = self.race.time;
            let active: Vec<_> = self
                .skid_marks
                .iter()
                .filter(|(_, _, _, born)| now - *born <= 8.0)
                .collect();
            for (p, right, fwd, born) in &active {
                let age = (now - *born).max(0.0);
                let alpha = (1.0 - age / 8.0) * 0.55;
                let color = ((alpha * 255.0) as u32) << 24;
                let half_len = 0.9;
                let half_wid = 0.11;
                let c = *p + glam::Vec3::Y * 0.02;
                for corner in [
                    c - right * half_wid - fwd * half_len,
                    c + right * half_wid - fwd * half_len,
                    c + right * half_wid + fwd * half_len,
                    c - right * half_wid + fwd * half_len,
                ] {
                    let clip = vp * corner.extend(1.0);
                    rvx.push(Rvx::from_clip(clip, lw, lh, color, 0.5, 0.5));
                }
            }
            let first = self.thrash.upload_vertices(&rvx);
            let mut indices = Vec::with_capacity(active.len() * 6);
            for q in 0..active.len() as u32 {
                let b = q * 4;
                indices.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
            }
            self.thrash.draw_indices(first, &indices, [1.0; 4])?;
        }
        // NFS4GST1 countdown camera sits inside the player's car (camera - racer0 =
        // forward*1.2325 + up*0.4999); the retail frame shows the grid ahead but
        // not its own car, so don't draw the player's car during the countdown.
        // Round 725: that was the Bumper CameraPose kind (2).  Exterior chase
        // kinds (Heli 3, Roof 4, High 5, Low 6) captured from a third-person
        // run look at the own car, so the kind lifts the hide rule for them
        // while the legacy/unspecified kind keeps the canonical restraint.
        let countdown_hides_own_car = self.race.countdown > 0.0 && self.countdown_hides_own_car();
        // Round728: R725 same-run replay mode replaces the computed own-car
        // block with the captured own-car draw cluster.
        let owncar_replay_tick = owncar_r725_replay_tick();
        if let Some(car) = self
            .car
            .as_ref()
            .filter(|_| !self.hide_car && !countdown_hides_own_car && owncar_replay_tick.is_none())
        {
            log::debug!(
                "car draw: {} verts, pos {:?}",
                car.mesh.vertices.len(),
                car.pos
            );
            // The reference's car covers about 30 percent of the frame width at the
            // uk_hud camera while ours covers 19, and pulling the camera closer
            // stretches the whole scene with it. A uniform model scale changes the
            // car alone (NFS4_CAR_SCALE / render.car_scale).
            let car_scale: f32 = std::env::var("NFS4_CAR_SCALE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(self.car_scale);
            // Round 727: the captured racer0 basis (raw_ad4 +0x34/+0x40/+0x4c)
            // is a full rotation (yaw + the suspension pitch/roll), not a pure
            // Y rotation. Use its axes for the own-car model so the geometry and
            // the sub_4F0A70 winding test see the same pose as retail.
            let own_rotation = match self.captured_own_basis {
                Some(b) if std::env::var("NFS4_OWN_BASIS_OFF").is_err() => {
                    glam::Mat4::from_mat3(glam::Mat3::from_cols(
                        glam::Vec3::from_array(b[0]),
                        glam::Vec3::from_array(b[1]),
                        glam::Vec3::from_array(b[2]),
                    ))
                }
                _ => {
                    glam::Mat4::from_rotation_y(car.yaw)
                        * glam::Mat4::from_rotation_z(car.roll)
                        * glam::Mat4::from_rotation_x(car.pitch)
                }
            };
            let model = glam::Mat4::from_translation(car.pos + glam::Vec3::Y * car.y_off)
                * own_rotation
                * glam::Mat4::from_scale(glam::Vec3::splat(car_scale));
            // Contact shadow: nested translucent quads (retail draws a soft blob
            // under each car, not a hard black patch).
            if std::env::var("NFS4_NO_SHADOW").is_err() {
                let mut shadow = Vec::new();
                let right = glam::Vec3::new(car.yaw.cos(), 0.0, -car.yaw.sin());
                let fwd = glam::Vec3::new(car.yaw.sin(), 0.0, car.yaw.cos());
                let c = car.pos + glam::Vec3::Y * 0.02;
                // `[light] carshadow` is an RGBA tint (alpha 111 for HILLS); split it
                // over the four layers so the total coverage matches.
                let sa = self.env.as_ref().map(|e| e.car_shadow[3]).unwrap_or(111) as u32;
                for (w, l, k) in [
                    (0.98, 1.95, 0.42f32),
                    (0.82, 1.70, 0.30),
                    (0.64, 1.42, 0.20),
                    (0.44, 1.12, 0.12),
                ] {
                    let col = ((sa as f32 * k) as u32).min(255) << 24;
                    for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                        let p = c + right * (sx * w) + fwd * (sz * l);
                        let clip = vp * p.extend(1.0);
                        shadow.push(Rvx::from_clip(clip, lw, lh, col, 0.5, 0.5));
                    }
                }
                debug_assert_eq!(shadow.len() % 4, 0);
                let first = self.thrash.upload_vertices(&shadow);
                self.thrash.set_texture(None);
                self.thrash.state.depth_test = true;
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                self.thrash.draw_indices(
                    first,
                    &quad_list_indices((shadow.len() / 4) as u32),
                    [1.0; 4],
                )?;
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
            }
            if std::env::var("NFS4_CAR_UV_DUMP").is_ok() {
                let (mut u0, mut u1, mut v0, mut v1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
                for v in &car.mesh.vertices {
                    u0 = u0.min(v.uv[0]);
                    u1 = u1.max(v.uv[0]);
                    v0 = v0.min(v.uv[1]);
                    v1 = v1.max(v.uv[1]);
                }
                log::info!("car uv range u {u0:.3}..{u1:.3} v {v0:.3}..{v1:.3}");
            }
            let mut car_rvx = Vec::with_capacity(car.mesh.vertices.len());
            let scene_env = crate::scene::SceneEnv::from_env();
            for (vi, v) in car.mesh.vertices.iter().enumerate() {
                let clip = vp * model * v.position.extend(1.0);
                let own_retail = match (self.captured_own_paint, self.captured_own_basis) {
                    (Some(paint), Some(basis)) => {
                        Some(crate::retail_runtime_layers::own_vertex_color_retail(
                            paint,
                            [v.normal.x, v.normal.y, v.normal.z],
                            car.shade_flags.get(vi).copied().unwrap_or(0),
                            &basis,
                        ))
                    }
                    _ => None,
                };
                let color = if let Some(c) = own_retail {
                    c
                } else {
                    match lighting {
                        Some(l) => {
                            let wn = glam::Mat3::from_mat4(model) * v.normal;
                            let mut shade = l.shade_with_env(wn, &scene_env);
                            // Retail's chase camera sits between the sun and the car
                            // in the references: rear faces read bright. A camera-fill
                            // term (NFS4_CAR_FILL) supplies that without touching the
                            // scene lighting.
                            let to_cam = (self.camera.position
                                - (model * v.position.extend(1.0)).truncate())
                            .normalize_or_zero();
                            let fill = scene_env.car_fill;
                            if fill > 0.0 {
                                let lam = wn.normalize_or_zero().dot(to_cam).max(0.0);
                                for c in &mut shade {
                                    *c += fill * lam;
                                }
                            }
                            // Fake contact darkening: lower body sits in the car's
                            // own shadow, so fade it slightly instead of AO maps.
                            let ground = 0.72 + 0.28 * (v.position.y / 0.9).clamp(0.0, 1.0);
                            for c in &mut shade {
                                *c *= ground;
                            }
                            let base = {
                                let c = crate::scene::modulate_shade(v.color, shade);
                                // NFS4_CAR_TINT="r,g,b": the reference's silver paint is
                                // brighter and much bluer than the raw art under our sky.
                                let t: [f32; 3] = std::env::var("NFS4_CAR_TINT")
                                    .ok()
                                    .and_then(|v| {
                                        let q: Vec<f32> = v
                                            .split(',')
                                            .filter_map(|x| x.trim().parse().ok())
                                            .collect();
                                        (q.len() == 3).then(|| [q[0], q[1], q[2]])
                                    })
                                    .unwrap_or([1.0, 1.0, 1.0]);
                                let ch = |sh: u32, k: f32| -> u32 {
                                    let x = ((c >> sh) & 0xFF) as f32 * k;
                                    (x.clamp(0.0, 255.0) as u32) << sh
                                };
                                (c & 0xFF00_0000) | ch(16, t[0]) | ch(8, t[1]) | ch(0, t[2])
                            };
                            let half = (l.sun + to_cam).normalize_or_zero();
                            let strength = std::env::var("NFS4_CAR_SPEC")
                                .ok()
                                .and_then(|v| v.parse::<f32>().ok())
                                .unwrap_or(1.4);
                            let exponent = std::env::var("NFS4_CAR_SPEC_POW")
                            .ok()
                            .and_then(|v| v.parse::<f32>().ok())
                            // The reference bezel measures about 10 px at 2730 wide; the previous
            // value (38 px, black) covered a large part of the mirror.
            .unwrap_or(10.0);
                            let spec =
                                wn.normalize_or_zero().dot(half).max(0.0).powf(exponent) * strength;
                            let add = (spec * 255.0) as u32;
                            let ch = |sh: u32| ((base >> sh) & 0xFF).saturating_add(add).min(255);
                            (base & 0xFF00_0000) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
                        }
                        None => v.color,
                    }
                };
                car_rvx.push(Rvx::from_clip(clip, lw, lh, color, v.uv[0], v.uv[1]));
            }
            let first_vertex = self.thrash.upload_vertices(&car_rvx);
            // Car meshes ship mixed winding and overlapping damage variants:
            // culling drops whole panels, so draw the car double-sided.
            self.thrash.state.cull = 0; // off: retail cull is a u8 state (0 = none)
                                        // The retail car art is crisp pixel art at this resolution; linear
                                        // filtering smears the tail lights into orange blobs.
            if std::env::var("NFS4_CAR_POINT").unwrap_or_else(|_| "1".into()) != "0" {
                self.thrash.set_point_filter(true);
            }
            let skip_batch = std::env::var("NFS4_SKIP_CAR_BATCH")
                .ok()
                .and_then(|v| v.parse::<usize>().ok());
            for (bi, batch) in car.mesh.batches.iter().enumerate() {
                if skip_batch == Some(bi) {
                    continue;
                }
                let tex = self.textures.get(&batch.texture).copied();
                self.thrash.set_texture(tex);
                // Round 727: retail sub_4F0A70 triangle submission. `two_sided`
                // (source flags & 4) always draws; the rest only when the
                // projected winding is front-facing. Same test as the retail
                // code: A = (y0-y1)(x2-x1), B = (y2-y1)(x0-x1); submit when
                // !(A > B) (dword_823C88 == 0 in the captured state).
                let mut kept: Vec<u32> = Vec::with_capacity(batch.indices.len());
                for tri in batch.indices.chunks_exact(3) {
                    let (a, b, c) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                    let (p0, p1, p2) = (&car_rvx[a], &car_rvx[b], &car_rvx[c]);
                    let lhs = (p0.y - p1.y) * (p2.x - p1.x);
                    let rhs = (p2.y - p1.y) * (p0.x - p1.x);
                    if car.two_sided.get(a).copied().unwrap_or(false) || !(lhs > rhs) {
                        kept.extend_from_slice(tri);
                    }
                }
                if kept.len() == batch.indices.len() {
                    self.thrash
                        .draw_indices(first_vertex, &batch.indices, [1.0; 4])?;
                } else if !kept.is_empty() {
                    self.thrash.draw_indices(first_vertex, &kept, [1.0; 4])?;
                }
            }
            // Retail pipelines use VK_CULL_MODE_NONE (verified in the RenderDoc
            // capture), so keep everything double-sided.
            self.thrash.state.cull = 0; // off: retail cull is a u8 state (0 = none)
                                        // Tail lights: three nested opaque quads per lamp (dark rim, red
                                        // body, bright core) so they read as glowing brake lights without
                                        // switching the blend state.
                                        // Off by default: the FCE art already carries the lenses, and these
                                        // quads sit at the bounding box's rear plane, so they land on the
                                        // rear deck rather than on the lamps (uk_hud then shows two orange
                                        // rectangles the reference does not have). NFS4_CAR_LAMPS re-enables
                                        // them for A/B.
            if let Some((min, max)) = self
                .car_bounds
                .filter(|_| std::env::var("NFS4_CAR_LAMPS").is_ok())
            {
                let rear = max.z + 0.02;
                let y = min.y + (max.y - min.y) * 0.60;
                let half_w = (max.x - min.x) * 0.5;
                let cx0 = (min.x + max.x) * 0.5;
                self.thrash.set_texture(None);
                self.thrash.state.depth_test = false;
                for sx in [-1.0f32, 1.0] {
                    let cx = cx0 + sx * half_w * 0.60;
                    // uk_hud's lenses measure (135,60,38) - a warm dark red with an
                    // orange core; the previous (0xFF806060) core was pink because
                    // its blue channel sat far too high.
                    for (w, h, color) in [
                        (0.135, 0.050, 0x7F10_1010u32),
                        (0.105, 0.038, 0xE0B0_2010),
                        (0.060, 0.022, 0xFFF0_8030),
                    ] {
                        let mut quad = Vec::with_capacity(4);
                        for (lx, ly) in [
                            (cx - w, y - h),
                            (cx + w, y - h),
                            (cx + w, y + h),
                            (cx - w, y + h),
                        ] {
                            let clip = vp * model * glam::Vec4::new(lx, ly, rear, 1.0);
                            quad.push(Rvx::from_clip(clip, lw, lh, color, 0.5, 0.5));
                        }
                        let first = self.thrash.upload_vertices(&quad);
                        self.thrash
                            .draw_indices(first, &[0, 1, 2, 0, 2, 3], [1.0; 4])?;
                    }
                }
                self.thrash.state.depth_test = true;
            }
        }

        // Round728: replay the R725 own-car cluster (OC/OD/OH + shadow + plate
        // + HB/wheels + reflection + additive glow) from the captured same-run
        // RDC ring while the computed block above is skipped.
        if let Some(tick) = owncar_replay_tick {
            if !self.hide_car && !countdown_hides_own_car && self.car.is_some() {
                self.draw_owncar_r725_replay(tick, lw, lh)?;
            }
        }

        // Round 318: tunnel_lights is an untextured heuristic strip pass.  The
        // pairfinal scene journal has zero texture=None draws in 100..6988;
        // at 4K this pass contributed all 5 engine-only scene grid points
        // (draw 183, 326 quads / 652 tris, two roof-light quads at y~675).
        // Keep it only as an explicit diagnostic, default off.
        if std::env::var_os("NFS4_TUNNEL_LIGHTS").is_some() {
            self.draw_tunnel_lights(&vp, lw, lh)?;
        }
        if let Some(cop) = &self.police {
            let t = self.race.time * 4.0;
            let phase = (t as u32) % 2;
            let colors = if phase == 0 {
                [0xFFFF_2020, 0xFF20_40FF]
            } else {
                [0xFF20_40FF, 0xFFFF_2020]
            };
            let right = glam::Vec3::new(cop.yaw.cos(), 0.0, -cop.yaw.sin());
            let mut rvx = Vec::new();
            for (k, color) in colors.iter().enumerate() {
                let c = self.police_pos + right * ((k as f32 - 0.5) * 0.5) + glam::Vec3::Y * 1.45;
                let half = glam::Vec3::new(0.18, 0.0, 0.12);
                for corner in [c - half, c + half, c + half * 0.2, c - half * 0.2] {
                    let clip = vp * corner.extend(1.0);
                    rvx.push(Rvx::from_clip(clip, lw, lh, *color, 0.5, 0.5));
                }
            }
            let first = self.thrash.upload_vertices(&rvx);
            self.thrash.state.depth_test = true;
            self.thrash.set_texture(None);
            self.thrash
                .draw_indices(first, &[0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7], [1.0; 4])?;
        }

        self.draw_opponents(&vp, lw, lh, lighting, hills_journal_state, &mut state_dump)?;

        if self.race.finished {
            self.thrash.state.depth_test = false;
            self.thrash.set_texture(None);
            self.thrash
                .draw_quad(0.0, 0.0, lw, lh, [0.0; 4], 0x9000_0000, [1.0; 4])?;
            let text = "FINISH";
            let scale = (lh / 480.0) * 2.4;
            let tw = self.text_width(text, scale);
            self.draw_text_bottom(
                text,
                (lw - tw) * 0.5,
                lh * 0.34 + self.text_height(scale),
                scale,
                0xFFFF_D040,
            )?;
            let small = (lh / 480.0) * 0.9;
            let mut lines = vec![format!(
                "POSITION {} / {}",
                self.race.position, self.race.racers
            )];
            if let Some(best) = self.race.best {
                lines.push(format!(
                    "BEST LAP {:02}:{:05.2}",
                    (best / 60.0) as u32,
                    best % 60.0
                ));
            }
            for (i, line) in lines.iter().enumerate() {
                let tw = self.text_width(line, small);
                self.draw_text_bottom(
                    line,
                    (lw - tw) * 0.5,
                    lh * 0.58 + i as f32 * lh * 0.07 + self.text_height(small),
                    small,
                    0xFFFF_FFFF,
                )?;
            }
        }
        // The reference captures are letterboxed (content y 85..1450 of 1536);
        // The bars sit over the scene but under the HUD, so the mirror and panels draw
        // over them exactly as retail does (the capture's mirror is not clipped).
        if let Ok(spec) = std::env::var("NFS4_LETTERBOX") {
            let parts: Vec<f32> = spec
                .split(',')
                .filter_map(|v| v.trim().parse().ok())
                .collect();
            if parts.len() == 2 {
                self.thrash.state.depth_test = false;
                self.thrash.set_texture(None);
                self.thrash.draw_quad(
                    0.0,
                    0.0,
                    lw,
                    lh * parts[0],
                    [0.0; 4],
                    0xFF00_0000,
                    [1.0; 4],
                )?;
                self.thrash.draw_quad(
                    0.0,
                    lh * (1.0 - parts[1]),
                    lw,
                    lh * parts[1],
                    [0.0; 4],
                    0xFF00_0000,
                    [1.0; 4],
                )?;
            }
        }

        // Retail race HUD paints an opaque black footer band over the 3D view
        // below y=17/18 of the logical height. All three 4K memory journals
        // (pairfinal / gstatecheck / gstatecheck2) have rows 2040..2159 black in
        // the centre (2040 = 2160*17/18), with the gauges and result panels drawn
        // on top. Previously our engine left the road visible there.
        self.thrash.set_fullframe_group("hud_tail");
        if !self.menu_active()
            && self.show_hud
            && !self.sky_enabled
            && std::env::var("NFS4_NO_HUD_BOTTOM_BAND").is_err()
        {
            // Round319: the sky path already paints journal sky draw 0 (its top
            // and bottom black bars, sky::retail_sky_backdrop) in group "sky".
            // The old full-width HUD footer band duplicated that bottom bar in
            // group "hud_tail" (1476/1549 engine-only hud points in Round318).
            // Keep it only when the sky path is disabled.
            self.thrash.state.depth_test = false;
            self.thrash.set_texture(None);
            self.thrash.draw_quad(
                0.0,
                lh * 17.0 / 18.0,
                lw,
                lh / 18.0,
                [0.0; 4],
                0xFF00_0000,
                [1.0; 4],
            )?;
        }

        // When the memory HUD plan is active it already contains the mirror
        // draws; the engine's live mirror is an approximation whose border
        // spilled a few pixels outside (residual max at 2251,338).
        // Round727: a frozen captured post-start frame (`captured_tick >
        // start_tick`) also uses the compiled retail HUD snapshot (see
        // `captured_poststart_hud`).
        let retail_hud_snapshot = self.race.countdown > 0.0 || self.captured_poststart_hud;
        let mirror_snapshot_active = retail_hud_snapshot
            && self.journal_hud_plan.is_empty()
            && self.retail_hud_main_ready()
            && self.retail_hud_mirror_ready();
        if self.live_mirror
            && !self.menu_active()
            && self.show_hud
            && self.journal_hud_plan.is_empty()
            && !mirror_snapshot_active
        {
            self.draw_live_mirror()?;
        }

        // Lens flare is disabled until a radial glow texture is available: the
        // placeholder renders as a flat quad (visible at the HILLS start).
        if self.lens_flare {
            self.draw_lens_flare(&vp, lw, lh)?;
        }

        if self.wrong_way && !self.menu_active() {
            let blink = (self.race.time * 2.0).fract() < 0.7;
            if blink {
                let scale = (lh / 480.0) * 1.1;
                let text = "WRONG WAY";
                let tw = self.text_width(text, scale);
                self.draw_text(text, (lw - tw) * 0.5, lh * 0.16, scale, 0xFFFF_3030)?;
            }
        }

        if !self.menu_active() && !self.race.finished {
            let scale = (lh / 480.0) * 3.2;
            let text = if self.race.go_timer > 0.0 {
                "GO!".to_string()
            } else if self.race.countdown > 0.0 {
                // Retail start lights (sub_51BBE0): only the last 192 ticks
                // show 3/2/1; the first 5 s of the 512-tick setup are silent.
                let elapsed = ((crate::timing::RETAIL_START_SECONDS - self.race.countdown)
                    * crate::timing::RETAIL_SIM_HZ as f32)
                    .max(0.0)
                    .min(crate::timing::RETAIL_START_TICK as f32)
                    as u32;
                let light = crate::timing::retail_countdown_light(
                    elapsed,
                    crate::timing::RETAIL_START_TICK,
                );
                if light == 0 {
                    String::new()
                } else {
                    format!("{light}")
                }
            } else {
                String::new()
            };
            // With the memory-journal light atlas enabled the countdown shows
            // the retail start-light panel (see draw_start_lights); the old
            // numeric fallback stays for builds without the atlas.
            let light_panel_ready = self.start_light_atlas.is_some() && self.race.countdown > 0.0;
            if !text.is_empty() && !light_panel_ready {
                let tw = self.text_width(&text, scale);
                self.draw_text(&text, (lw - tw) * 0.5, lh * 0.32, scale, 0xFFFF_D040)?;
            }
        }

        if self.menu_active() {
            self.draw_menu(lw, lh)?;
        } else {
            // The plate and tail-light glow belong to the car, not the HUD, so they
            // are drawn even when the HUD is off (uk_tunnel has no HUD but its car
            // still shows lit lamps and the plate).
            if !self.hide_car {
                // Round728: in R725 replay mode the plate quad (ev1082) and the
                // tail-light glow quads (ev1092..1112) are already part of the
                // captured own-car cluster drawn above.
                if owncar_replay_tick.is_none() {
                    self.draw_plate(&vp, lw, lh)?;
                    if std::env::var("NFS4_NO_TAILGLOW").is_err() {
                        self.draw_tail_lights(&vp, lw, lh)?;
                    }
                }
            }
            if self.show_hud {
                if self.journal_trf_tex.len() == 2 {
                    self.draw_journal_trf(lh)?;
                }
                // Memory HUD tail (draws 6989..7393) replay when requested:
                // exact journal SetState/SetTexture/DrawMesh order (events
                // 8043..8639). It replaces (not overlays) our approximated
                // HUD: alpha-blended sprites over the engine HUD left ghost
                // gauges (max diff 242 at bottom-right).
                if !self.journal_hud_plan.is_empty() {
                    self.apply_journal_hud_plan()?;
                } else if retail_hud_snapshot && self.retail_hud_main_ready() {
                    // Round383: journal draws 6979..6988 (true-retail1455 RDC
                    // draws465..474, pipeline448) are the main-view lens-flare
                    // star sprites.  They precede the main HUD snapshot and
                    // use the same glw3/glw0 textures as the mirror stars.
                    self.draw_retail_lens_flare_main(lh)?;
                    // Round319: retail main HUD (journal draws 6989..7209) from
                    // the compiled numeric table + real slot0/219/217 textures.
                    self.draw_retail_hud_main(lh)?;
                    // Round320: journal mirror draws 7210..7393 (sky 42 +
                    // scene 136 + tail 4 + bezel 2 = 184 draws / 340 tris) in
                    // journal order: after main HUD, before start lights.
                    // Retail installs default to Rear-view ON. The compiled
                    // HUD snapshot replaces the live fallback, so it obeys the
                    // same saved setting as `draw_live_mirror` (and can be
                    // disabled explicitly).
                    if self.live_mirror && self.retail_hud_mirror_ready() {
                        self.draw_retail_hud_mirror(lh)?;
                    }
                } else {
                    // Round663: the countdown retail-HUD snapshot table is only
                    // drawn when its stage-1 memory-shadow textures were found.
                    // If they are missing (e.g. a run from a git worktree whose
                    // build/recon is absent) the fallback HUD is a completely
                    // different renderer (live POSITION/list, approximated
                    // gauges).  Say so once instead of silently changing the
                    // comparison target.
                    if self.race.countdown > 0.0 {
                        static WARNED: std::sync::atomic::AtomicBool =
                            std::sync::atomic::AtomicBool::new(false);
                        if !WARNED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                            log::warn!(
                                "countdown HUD: retail snapshot textures not found (set NFS4_RETAIL_HUD_TEX or run from the main checkout); using fallback draw_hud + draw_opponent_list"
                            );
                        }
                    }
                    self.draw_hud(lw, lh)?;
                    self.draw_opponent_list(lw, lh)?;
                }
                if self.start_light_atlas.is_some() && self.race.countdown > 0.0 {
                    self.draw_start_lights(lw, lh)?;
                }
            }
        }

        if let Some((x, y, w, h, pixels)) = self.pending_rect_top.take() {
            self.thrash.write_rect(x, y, w, h, &pixels)?;
        }
        log::debug!("frame end");
        self.thrash.end_frame()?;
        log::debug!("frame presented");
        self.frames += 1;
        self.frames_presented += 1;
        let elapsed = self.last_log.elapsed().as_secs_f32();
        if elapsed >= 2.0 {
            self.fps = self.frames as f32 / elapsed;
            let (calls, tris) = self.thrash.stats();
            log::info!(
                "fps {:.1} | draws {} tris {} | pos {:.1},{:.1},{:.1}",
                self.fps,
                calls,
                tris,
                self.camera.position.x,
                self.camera.position.y,
                self.camera.position.z
            );
            if let Some(car) = &self.car {
                log::debug!(
                    "slip {:.3} rad, roll {:.3}, speed {:.1} m/s",
                    car.slip,
                    car.roll,
                    car.speed
                );
            }
            log::info!(
                "wall hits: {} skid marks: {}",
                self.wall_hits,
                self.skid_marks.len()
            );
            if let Some(car) = &self.car {
                log::debug!(
                    "car pos {:?} speed {:.1} cam {:?}",
                    car.pos,
                    car.speed,
                    self.camera.position
                );
            }
            self.frames = 0;
            self.last_log = Instant::now();
        }
        Ok(true)
    }
}
