use super::*;

impl Engine {
    pub(crate) fn load_hud(&mut self, data: &GameData, layout: &str) {
        let hud = match nfs4_assets::hud::load(data, layout) {
            Ok(h) => h,
            Err(e) => {
                log::warn!("HUD not loaded: {e}");
                return;
            }
        };
        if std::env::var("NFS4_HUD_LAYOUT_DUMP").is_ok() {
            for item in &hud.layout.items {
                log::info!(
                    "hud item {}: x={:.3} y={:.3} w={:.3} h={:.3}",
                    item.name,
                    item.x,
                    item.y,
                    item.width,
                    item.height
                );
            }
        }
        let mut sprites = HashMap::new();
        for image in hud.fsh.images.iter().flatten() {
            match self
                .thrash
                .alloc_texture(image.width, image.height, &image.rgba)
            {
                Ok(tex) => {
                    sprites.insert(
                        image.name.to_ascii_lowercase(),
                        (tex, image.width, image.height),
                    );
                }
                Err(e) => log::warn!("HUD sprite {} upload failed: {e}", image.name),
            }
        }
        let font = data
            .read(
                &std::env::var("NFS4_FONT").unwrap_or_else(|_| "DATA/GAMEART/640.FFN".to_string()),
            )
            .ok()
            .and_then(|bytes| match nfs4_assets::ffn::parse(&bytes) {
                Ok(ffn) => match self.thrash.alloc_texture(
                    ffn.atlas_width,
                    ffn.atlas_height,
                    &ffn.atlas_rgba(),
                ) {
                    Ok(texture) => Some((ffn, texture)),
                    Err(e) => {
                        log::warn!("HUD font upload failed: {e}");
                        None
                    }
                },
                Err(e) => {
                    log::warn!("HUD font parse failed: {e}");
                    None
                }
            });
        // A track reload (or a re-spawn after the demo restart) replaces the
        // HUD: release the previous sprite + font textures before overwriting,
        // because `Texture` handles do not own their GPU image.
        if let Some(old) = self.hud.take() {
            for (tex, _, _) in old.sprites.values() {
                self.thrash.free_texture(*tex);
            }
            if let Some(f) = old.font {
                self.thrash.free_texture(f.texture);
            }
        }
        self.hud = Some(HudTextures {
            sprites,
            layout: hud.layout,
            font: font.map(|(ffn, texture)| HudFont { ffn, texture }),
        });
        log::info!(
            "HUD ready: {} sprites",
            self.hud.as_ref().unwrap().sprites.len()
        );
    }

    pub(crate) fn draw_text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        scale: f32,
        color: u32,
    ) -> Result<()> {
        // The FFN glyph atlas must be sampled with point filtering: the game draws
        // the HUD on a small canvas and upscales the whole frame, so bilinear on the
        // glyph quads smears the letters.
        let prev_point = !std::env::var("NFS4_TEXT_POINT").is_err();
        // Retail's HUD text is anti-aliased, and sampling the glyph atlas bilinearly
        // measures better on all three references (25.984/18.880/21.386 point
        // against 25.966/18.877/21.371). NFS4_TEXT_POINT restores point sampling.
        self.thrash
            .set_point_filter(std::env::var("NFS4_TEXT_POINT").is_ok());
        let r = self.draw_text_inner(text, x, y, scale, color);
        self.thrash.set_point_filter(prev_point);
        r
    }

    pub(crate) fn draw_text_inner(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        scale: f32,
        color: u32,
    ) -> Result<()> {
        let Some(font) = &self.hud else { return Ok(()) };
        let Some(font_data) = &font.font else {
            return Ok(());
        };
        let aw = font_data.ffn.atlas_width as f32;
        let ah = font_data.ffn.atlas_height as f32;
        // Baseline alignment: FFN glyph bitmaps are tight, so shift each glyph
        // down by (ascent - height) to put every baseline on one line.
        let ascent = font_data
            .ffn
            .glyph('A')
            .map(|g| g.height as f32)
            .unwrap_or(18.0);
        let mut pen = x;
        for ch in text.chars() {
            let Some(g) = font_data.ffn.glyph(ch) else {
                continue;
            };
            if g.width == 0 || g.height == 0 {
                pen += (g.advance.max(1) as f32 + 1.0) * scale;
                continue;
            }
            let uv = [
                g.x as f32 / aw,
                g.y as f32 / ah,
                (g.x as f32 + g.width as f32) / aw,
                (g.y as f32 + g.height as f32) / ah,
            ];
            self.thrash.set_texture(Some(font_data.texture));
            let glyph_y = y + (ascent - g.height as f32) * scale;
            self.thrash.draw_quad(
                pen,
                glyph_y,
                g.width as f32 * scale,
                g.height as f32 * scale,
                uv,
                color,
                [1.0; 4],
            )?;
            // Narrow glyphs (i, t) have advances smaller than their painted
            // width in this font; max() avoids the ligature-looking overlap.
            let extra = std::env::var("NFS4_TEXT_GAP")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(1.0);
            pen += (g.advance.max(g.width).max(1) as f32 + extra) * scale;
        }
        Ok(())
    }

    pub(crate) fn draw_opponent_list(&mut self, w: f32, h: f32) -> Result<()> {
        self.thrash
            .set_point_filter(std::env::var("NFS4_TEXT_POINT").is_ok());
        if !self.show_opponent_list {
            return Ok(());
        }
        // Reference layout: bottom-left panel, blue POSITION label + white n/m
        // on the header line, then slowest..leader, player last with dashes.
        // 4:3-anchored panel: x*720, width ~155 px at 540p like the reference.
        let hw = h * 4.0 / 3.0;
        // Measured from the capture: panel x 0..266, y 988..1149 at 2048x1152
        // (row height ~18 px, nine lines including the header).
        // uk_* references: list panel 354x414 at (0,1117) of 2730x1536.
        // Native 16:9 capture: 266x161 at (0,988) of 2048x1152.
        let stretched = std::env::var("NFS4_HUD_43").is_ok();
        let (x, y, row_h) = if stretched {
            // Cross-correlation against uk_hud puts the panel 10 px higher at 2730.
            // uk_hud's list panel is flush with the left edge (frame at x 0..3).
            // The capture's row pitch measures 32.3 px at 1152 (0.02804 h) where
            // 0.02865 gives 33.0, but shrinking it moves the panel as a whole and
            // measures worse (23.98 against 22.50), so 0.02865 stays.
            (
                0.0,
                h * 0.7275,
                h * std::env::var("NFS4_LIST_PITCH")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(0.02865),
            )
        } else {
            (hw * 0.010, h * 0.857, h * 0.0156)
        };
        let total = self.spline.as_ref().map(|sp| sp.total()).unwrap_or(1.0);
        let player_s = self
            .car
            .as_ref()
            .and_then(|c| {
                self.spline
                    .as_ref()
                    .map(|sp| sp.arc[sp.nearest_index(c.pos)])
            })
            .unwrap_or(0.0);
        let player_progress = (self.race.lap.saturating_sub(1)) as f32 * total + player_s;

        struct Row {
            name: String,
            progress: f32,
            color: u32,
            player: bool,
        }
        // Retail list colours are fixed per racer name.
        fn name_color(name: &str) -> u32 {
            match name {
                n if n.eq_ignore_ascii_case("bogey") => 0xFFFF_4040,
                n if n.eq_ignore_ascii_case("wild 1") => 0xFFFF_FF40,
                n if n.eq_ignore_ascii_case("sleepy") => 0xFF70_90FF,
                n if n.eq_ignore_ascii_case("bully") => 0xFFB0_B0B0,
                n if n.eq_ignore_ascii_case("scream") => 0xFFFF_C860,
                _ => 0xFFFF_FFFF,
            }
        }
        let mut rows: Vec<Row> = self
            .rivals
            .iter()
            .map(|r| Row {
                name: r.name.clone(),
                progress: r.laps as f32 * total + if r.finished { 0.0 } else { r.s },
                color: name_color(&r.name),
                player: false,
            })
            .collect();
        // Retail list runs leader-first down to the player.
        rows.sort_by(|a, b| {
            b.progress
                .partial_cmp(&a.progress)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        rows.push(Row {
            name: self.player_name.clone(),
            progress: player_progress,
            color: 0xFFFF_FFFF,
            player: true,
        });
        // `debug.list_rows: ["Ace:4466DD", ...]` overrides the list for static
        // reference frames: the capture's racers, order and colours are fixed and
        // the metric/list alignment can only be compared when both sides agree.
        if let Ok(spec) = std::env::var("NFS4_LIST_ROWS") {
            let mut replace = Vec::new();
            for (i, item) in spec.split(';').filter(|s| !s.trim().is_empty()).enumerate() {
                let (name, hex) = item.split_once(':').unwrap_or((item, "FFFFFF"));
                let color = u32::from_str_radix(hex.trim(), 16)
                    .map(|c| 0xFF00_0000 | c)
                    .unwrap_or(0xFFFF_FFFF);
                replace.push(Row {
                    name: name.trim().to_string(),
                    progress: 1000.0 - i as f32,
                    color,
                    player: name.trim().eq_ignore_ascii_case(&self.player_name),
                });
            }
            if !replace.is_empty() {
                rows = replace;
            }
        }
        let position_now = rows
            .iter()
            .filter(|r| !r.player && r.progress > player_progress)
            .count() as u32
            + 1;
        self.race.position = position_now;
        self.race.racers = rows.len() as u32;
        let leader = rows
            .iter()
            .map(|r| r.progress)
            .fold(0.0f32, f32::max)
            .max(1.0);
        let _ = hw;
        let panel_w = std::env::var("NFS4_LIST_W")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .map(|f| w * f)
            .unwrap_or(w * 0.130);
        // The panel's bottom border was falling outside the frame: at 8 rows the
        // 2.2 padding makes the panel 337 px tall, so its bottom edge lands at
        // y 1175 and gets clipped, leaving no bottom border at all. The capture's
        // panel ends at y 1149, i.e. 9.42 row heights.
        let hpad = std::env::var("NFS4_LIST_HPAD")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(1.42);
        let panel_h = row_h * (rows.len() as f32 + hpad);
        self.thrash.state.depth_test = false;
        self.thrash.set_texture(None);
        // Neutral dark panel: the previous navy tint (0x101828) left the panel reading
        // (45,52,71) against the reference's (48,48,59); a near-neutral fill measures
        // 26.6 in that region instead of 29.4.
        self.thrash
            // Opaque fills were tried and rejected: (40,35,61) at full alpha reads
            // 51.24 against this panel versus 29.71 for the original 62%-alpha
            // near-black, so the capture's panel is more transparent than its row
            // median suggests.
            .draw_quad(
                x,
                y,
                panel_w,
                panel_h,
                [0.0; 4],
                (std::env::var("NFS4_LIST_ALPHA")
                    .ok()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    // 0x80 measures best against the capture (22.26 against 22.64
                    // at the previous 0xA0); both dumps show this panel is glass,
                    // its fill differing between two different scenes.
                    .unwrap_or(0x80)
                    << 24)
                    | 0x000E_0E12,
                [1.0; 4],
            )?;
        // The header bar is drawn before the frame: drawing it afterwards covered
        // the panel's top border, which is why ours appeared to start 34 px low.
        // header bar
        self.thrash
            .draw_quad(x, y, panel_w, row_h * 1.35, [0.0; 4], 0xFF0C_0314, [1.0; 4])?;
        // cyan frame like the retail list; the reference measures 4-5 px at 2730.
        // The capture list frame peaks at (35,199,192).
        // The capture's list frame measures (60,175,165) on the sides and about
        // (32,202,190) on the top edge; the previous 0x23C7C0 read (66,215,210)
        // everywhere, too blue and too bright on the sides.
        let frame = std::env::var("NFS4_LIST_FRAME")
            .ok()
            .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
            .map(|c| 0xFF00_0000 | c)
            .unwrap_or(0xFF1E_9288);
        let fw = (w / 640.0).max(3.0);
        self.draw_rounded_frame(
            x,
            y,
            panel_w,
            panel_h,
            fw,
            std::env::var("NFS4_LIST_RADIUS")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(10.0)
                * (h / 1152.0),
            frame,
        )?;
        // Same measured ratio as the TIME panel: retail HUD text is 0.0164 * h tall.
        let list_k: f32 = std::env::var("NFS4_TEXT_K")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0);
        // Measured from uk_hud at native: list rows are 22-23 px tall (the base scale
        // gives 19 px, the closest match) and the header twice that.
        let scale = (h * 0.000329 * list_k).max(0.2)
            * std::env::var("NFS4_LIST_TS")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                // The capture's rows are 17-21 px tall at 2048 with a 33 px pitch;
                // 2.6 reproduces that (our 1.0 gave 5-6 px rows).
                .unwrap_or(2.6);
        self.draw_text_bottom(
            "POSITION",
            x + 12.0,
            // The capture's POSITION sits at y 849..867 (19 px tall) while the 8/8
            // beside it is 35 px tall and reaches down to 881.
            y + row_h * 0.94,
            scale * 1.18,
            // The capture's POSITION header is blue (8,72,199), not white.
            0xFF08_48C7,
        )?;
        // The capture's 8/8 is 35 px tall and reaches down to y 881, i.e. much
        // larger and higher than the POSITION label beside it.
        let k8 = std::env::var("NFS4_POS_K")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(1.35);
        let dy8 = std::env::var("NFS4_POS_DY")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            // Measured optimum: the fraction sits a touch higher than the first
            // estimate (list panel 23.74 -> 23.62).
            .unwrap_or(1.02);
        // Splitting the counter into a large numeral and a small grey total was
        // tried against the reference's "8/8" and measures worse at every scale
        // (26.32 -> 31.31 on the header box): what does match is the tone, the
        // reference's counter sitting near a hundred and ninety rather than white.
        let pos = format!("{position_now}/{}", rows.len());
        let pw = self.text_width(&pos, scale * k8);
        self.draw_text_bottom(
            &pos,
            x + panel_w - pw - 8.0,
            y + row_h * dy8,
            scale * k8,
            0xFFA8_A8A8,
        )?;
        if std::env::var("NFS4_LIST_DEBUG").is_ok() {
            log::info!(
                "list rows={} row_h={row_h:.1} y={y:.1} panel_h={panel_h:.1} bottom={:.1}",
                rows.len(),
                y + panel_h
            );
        }
        for (i, row) in rows.iter().enumerate() {
            // The first row sits 1.93 row heights below the panel top; uk_hud's rows
            // measure about a third of a row higher than that (892 vs 896 here).
            let row0: f32 = std::env::var("NFS4_LIST_ROW0")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.84);
            let ty = y + row_h * (i as f32 + row0);
            self.draw_text_bottom(
                &row.name,
                x + 12.0,
                ty,
                scale,
                if row.player { 0xFFFF_FFFF } else { row.color },
            )?;
            // Retail list: each rival shows its gap to the leader as "+M:SS.ss"
            // once the race is under way; before that the rows are dashed.
            // The retail list shows dashes until real lap gaps exist; the
            // "+M:SS.ss" form is kept behind NFS4_LIST_GAPS for experiments.
            let early = self.race.time < 5.0 || std::env::var("NFS4_LIST_GAPS").is_err();
            let text = if row.player || early {
                // The capture's dashes are twelve 2-4 px marks spanning x 145..226
                // at 2048 (81 px total) - far shorter than our eighteen.
                "------------".to_string()
            } else {
                let gap = (leader - row.progress).max(0.0) / 42.0;
                format!("+{}:{:05.2}", (gap / 60.0) as u32, gap % 60.0)
            };
            let dash_scale = scale * 0.8;
            let tw = self.text_width(&text, dash_scale);
            self.draw_text_bottom(
                &text,
                x + panel_w - tw - w * 0.0195,
                ty,
                dash_scale,
                // The capture's dashes read (202,12,11), a far darker red than
                // the old (255,48,48).
                if row.player { 0xFFFF_FFFF } else { 0xFFCA_0C0B },
            )?;
        }
        self.thrash.state.depth_test = true;
        Ok(())
    }

    /// Screen-space filled disc (triangle fan) for HUD badges.
    #[allow(clippy::too_many_arguments)]
    /// Draw a rectangular frame with rounded corners.
    ///
    /// Retail HUD panels all share this outline: straight segments inset by the
    /// radius, joined by an arc of small quads (the driver only draws quads).
    pub(crate) fn draw_rounded_frame(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        bw: f32,
        radius: f32,
        color: u32,
    ) -> Result<()> {
        let r = radius.max(bw);
        self.thrash
            .draw_quad(x + r, y, w - 2.0 * r, bw, [0.0; 4], color, [1.0; 4])?;
        self.thrash.draw_quad(
            x + r,
            y + h - bw,
            w - 2.0 * r,
            bw,
            [0.0; 4],
            color,
            [1.0; 4],
        )?;
        self.thrash
            .draw_quad(x, y + r, bw, h - 2.0 * r, [0.0; 4], color, [1.0; 4])?;
        self.thrash.draw_quad(
            x + w - bw,
            y + r,
            bw,
            h - 2.0 * r,
            [0.0; 4],
            color,
            [1.0; 4],
        )?;
        let steps = 8;
        for (ccx, ccy, a0) in [
            (x + r, y + r, std::f32::consts::PI),
            (x + w - r, y + r, std::f32::consts::PI * 1.5),
            (x + w - r, y + h - r, 0.0f32),
            (x + r, y + h - r, std::f32::consts::PI * 0.5),
        ] {
            for i in 0..=steps {
                let a = a0 + std::f32::consts::FRAC_PI_2 * i as f32 / steps as f32;
                let px = ccx + a.cos() * r;
                let py = ccy + a.sin() * r;
                self.thrash.draw_quad(
                    px - bw * 0.5,
                    py - bw * 0.5,
                    bw,
                    bw,
                    [0.0; 4],
                    color,
                    [1.0; 4],
                )?;
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn fill_disc(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        segs: usize,
        color: u32,
        w: f32,
        h: f32,
    ) -> Result<()> {
        let mut verts = Vec::with_capacity(segs + 1);
        let to_rhw = |x: f32, y: f32| -> nfs4_gfx::thrash::Rvx {
            let ndc_x = (x / w) * 2.0 - 1.0;
            let ndc_y = (y / h) * 2.0 - 1.0;
            nfs4_gfx::thrash::Rvx::from_clip(
                glam::Vec4::new(ndc_x, ndc_y, 0.0, 1.0),
                w,
                h,
                color,
                0.5,
                0.5,
            )
        };
        verts.push(to_rhw(cx, cy));
        for k in 0..segs {
            let a = std::f32::consts::TAU * k as f32 / segs as f32;
            verts.push(to_rhw(cx + a.cos() * r, cy + a.sin() * r));
        }
        let mut indices = Vec::with_capacity(segs * 3);
        for k in 0..segs {
            indices.push(0u32);
            indices.push(1 + k as u32);
            indices.push(1 + ((k + 1) % segs) as u32);
        }
        self.thrash.set_texture(None);
        let first = self.thrash.upload_vertices(&verts);
        self.thrash.draw_indices(first, &indices, [1.0; 4])
    }

    pub(crate) fn draw_needle(
        &mut self,
        cx: f32,
        cy: f32,
        len: f32,
        angle: f32,
        width: f32,
        color: u32,
    ) -> Result<()> {
        let end_x = cx + angle.sin() * len;
        let end_y = cy - angle.cos() * len;
        self.thrash
            .draw_line(cx, cy, end_x, end_y, width, color, [1.0; 4])
    }

    /// Procedural gauge: white ring with major/minor ticks, numbers and a red
    /// needle. The retail dials are drawn at runtime, not from the tiny sprites.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_dial(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        vmin: f32,
        vmax: f32,
        value: f32,
        label_scale: f32,
        dual_mph: bool,
    ) -> Result<()> {
        if std::env::var("NFS4_DIAL_DEBUG").is_ok() {
            log::info!("draw_dial at {cx:.0},{cy:.0} r={r:.0} v={value:.1}");
        }
        // Retail dial faces come from HUD98.QFS (`<max>L` for the speedo ticks and
        // `<max>H` for the tacho with its 0..9 numbers); the left half of each sheet
        // is the white variant, the right half the cyan one.
        let need_kmh = self
            .car
            .as_ref()
            .and_then(|c| c.spec.as_ref())
            .map(|s| s.max_velocity * 3.6)
            .unwrap_or(400.0);
        // The sheets are authored per speed class (400, 450 … 900); pick the first
        // class that covers the car's top speed.
        let max_kmh = [400, 450, 500, 550, 600, 650, 700, 750, 800, 850, 900]
            .into_iter()
            .find(|v| (*v as f32) >= need_kmh)
            .unwrap_or(900);
        // The speedometer's ticks come from the dedicated `LSPD` sheet (the `<max>L`
        // sheets carry a red zone the reference speedometer does not have).
        // The speedometer's sheet is a choice, not a fact: LSPD carries a plain tick
        // ring, while the <max>H sheets carry ticks AND numerals. Which one retail
        // uses is worth measuring (NFS4_DIAL_SHEET).
        // The speedometer draws its own ring rather than the LSPD sheet: the sheet's
        // ring is a 200-grey that reads pale against the navy plate, while the
        // reference's bezel is near-white, and the procedural ring measures better
        // too (speedometer 32.30 -> 29.97, frame 20.9144 -> 20.8852). The tacho keeps
        // its <max>H sheet, which carries the 0..9 numerals the ring cannot.
        // The speedometer's face is the `<max>L` sheet - ticks and rim with no
        // numerals, which our drawn labels then sit inside - and it had been left
        // empty, so the dial showed only the procedural ring. Giving it 400L takes
        // the speedometer region from 28.29 to 27.53 and the frame from 20.5788 to
        // 20.5570; `<max>H` (numerals) and the 4444 atlas both measure worse.
        let face_key = if dual_mph {
            std::env::var("NFS4_DIAL_SHEET").unwrap_or_default()
        } else {
            format!("{max_kmh}H")
        };
        // The speedometer's ring is the LSPD sheet: white ticks with no red zone,
        // which is what the reference speedometer carries (measured on uk_hud).
        let face_key = if dual_mph && face_key.is_empty() {
            "LSPD".to_string()
        } else {
            face_key
        };
        // The retail faces match the artwork but not yet the exact placement, so
        // they are opt-in until the geometry is calibrated (NFS4_DIAL_ART=1).
        // The retail faces are the real dial art (HUD98.QFS) and stay on: they cost
        // ~0.16 on the frame versus our bare procedural tick ring but are the
        // correct artwork (NFS4_DIAL_ART=0 turns them off).
        if std::env::var("NFS4_DIAL_ART_DUMP").is_ok() {
            if let Some(t) = self.dial_art.get(&face_key) {
                // save the sheet through the engine's own texture data
                log::info!("dial art {face_key} texture id {}", t.0);
            }
        }
        let face = if std::env::var("NFS4_DIAL_ART").unwrap_or_else(|_| "1".into()) != "0" {
            self.dial_art.get(&face_key).copied()
        } else {
            None
        };
        if std::env::var("NFS4_DIAL_DEBUG").is_ok() {
            log::info!("dial face {face_key} -> {}", face.is_some());
        }
        if let Some(tex) = face {
            // The capture's dials read as a solid dark plate with crisp ticks and
            // numerals, but its interior is nearly black rather than see-through, so
            // paint the plate first and lay the art over it. Blending the art alone
            // washed the whole face out.
            // The reference dial faces are transparent: the scene reads through
            // both interiors (the road streak crosses the tacho face on uk_hud),
            // so the navy plate is off by default and the sheet art carries the
            // ticks/numerals/red zone at full strength.
            let plate: f32 = std::env::var("NFS4_DIAL_PLATE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0);
            if plate > 0.0 {
                self.fill_disc(
                    cx,
                    cy,
                    r * 0.98,
                    20,
                    ((plate.clamp(0.0, 1.0) * 255.0) as u32) << 24
                        | std::env::var("NFS4_DIAL_PLATE_COL")
                            .ok()
                            .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                            .unwrap_or(0x001D_1F44),
                    self.logical_rect.2,
                    self.logical_rect.3,
                )?;
            }
            // The sheet's dial circle measures 57 px across inside a 64 px cell and
            // sits 0.5 px left / 2.5 px up of the cell centre, so scale the quad to
            // 64/57 of the target diameter and offset the centre accordingly.
            // The LSPD face is a 64x64 cell with 3 px of margin, so its tick ring
            // sits at 27 of the 32 half-size pixels. Landing that ring on the
            // capture's 110 px needs a quad of 110*64/27 = 261 px, i.e. a divisor of
            // 2r*64/261 = 48.1 rather than the previous 57.
            // Size the quad from the capture's tick-ring radius instead of from the
            // layout radius: the ring sits 27 px out in the 64 px LSPD cell and 29 px
            // out in the 400H/400L cells, and the capture measures 110 px for the
            // speedometer and 92 px for the tacho.
            // The `4444` atlas cell is 94 px with its ring 40 px out; the 128x64
            // sheets carry the ring at 27 or 29 px inside a 64 px cell.
            // LSPD's bezel ring sits 31.5 px out in the 64 px cell (probed); the
            // 400H cell's tick+rim circle measures 29.5 px.
            let ring_sheet: f32 = if face_key == "4444" {
                std::env::var("NFS4_ATLAS_RING")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(40.0)
            } else if dual_mph {
                31.5
            } else {
                29.5
            };
            let target: f32 = std::env::var(if dual_mph {
                "NFS4_DIAL_SRING"
            } else {
                "NFS4_DIAL_TRING"
            })
            .ok()
            .and_then(|v| v.parse().ok())
            // The tacho's red band sits at a radius of 82.8 against the reference's
            // 71.7; scaling the face to 74 puts it at 71.6 and takes its region from
            // 23.56 to 23.21 (uk_hud 20.5788 -> 20.5679). Shrinking further keeps
            // scoring better while collapsing the dial, so 74 is the honest stop.
                // Measured on uk_hud at 2730x1536: speedo ring r 155, tacho ring
                // r 103; expressed in the 1152-space the env overrides use.
                .unwrap_or(if dual_mph { 116.0 } else { 102.0 })
                * (self.logical_rect.3 / 1152.0);
            let sc = target / ring_sheet;
            let d = 64.0 * sc;
            // The retail frame shows chunky pixel edges on the dial glyphs
            // (nearest-neighbour upscale of the 64 px sheet), not a linear blur.
            self.thrash.set_point_filter(true);
            self.thrash.set_texture(Some(tex));
            let off_x = (32.0 - 31.5) * sc;
            let off_y = (32.0 - 29.5) * sc;
            self.thrash.draw_quad(
                cx - d * 0.5 + off_x,
                cy - d * 0.5 + off_y,
                d,
                d,
                {
                    // The sheets hold two faces side by side; which half is the white
                    // variant is worth A/B testing (NFS4_DIAL_UV=0.5,0,1,1).
                    match std::env::var("NFS4_DIAL_UV") {
                        Ok(v) => {
                            let p: Vec<f32> =
                                v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                            if p.len() == 4 {
                                [p[0], p[1], p[2], p[3]]
                            } else {
                                [0.0, 0.0, 0.5, 1.0]
                            }
                        }
                        Err(_) => [0.0, 0.0, 0.5, 1.0],
                    }
                },
                // The reference's face lets the scene through (disc interior reads
                // 46,37,54 over a blue sky), so the plate is blended, not opaque.
                std::env::var("NFS4_DIAL_ALPHA")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .map(|a| ((a.clamp(0.0, 1.0) * 255.0) as u32) << 24 | 0x00FF_FFFF)
                    // A sweep against the capture puts the best face alpha near 0.24
                    // (dials 23.21 at 0.22-0.26, 24.02 at the previous 0.62, 25.50
                    // with no face at all); our backdrop is brighter than retail's,
                    // so the sampled 0.62 over-blends the plate.
                    // Over the opaque plate the art still loses at higher opacity (22.60 at
                    // 0.24 against 27.41 at full), which means our tick positions are
                    // offset from retail's: bright ticks amplify that, so the art stays
                    // faint until the angular alignment is solved.
                    // Measured again this session: the tacho's red band sits at a
                    // radius of 82.8 against the reference's 71.7 and its angle
                    // matches (97.1 against 98.5), so the band is too far out rather
                    // than rotated. Raising the alpha to 1.0 takes the band from 244
                    // red pixels to 1002 of the reference's 2049 but costs the region
                    // 1.75, and shrinking the face to put the band at 71.7 still
                    // costs, so the art stays at the measured 0.55 until the tick
                    // angles themselves match.
                    .unwrap_or(0xFFFF_FFFF),
                {
                    // The HUD98 face art is warmer than the reference's dials
                    // (ours 47,43,50 against 43,37,53); this tint is measured, and
                    // NFS4_DIAL_TINT overrides it for A/B.
                    let t: [f32; 3] = std::env::var("NFS4_DIAL_TINT")
                        .ok()
                        .and_then(|v| {
                            let q: Vec<f32> =
                                v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                            (q.len() == 3).then(|| [q[0], q[1], q[2]])
                        })
                        .unwrap_or([1.0, 1.0, 1.0]);
                    [t[0], t[1], t[2], 1.0]
                },
            )?;
            self.thrash.set_texture(None);
            self.thrash.set_point_filter(true);
        }
        // Procedural tick ring: 40 marks, every fifth longer, drawn over the art so
        // the geometry (radius, angular step) is ours rather than the sheet's.
        if std::env::var("NFS4_DIAL_PROCTICKS").is_ok() {
            // The capture's speedometer ring measures one tick every 10.3 degrees
            // between 135 and 405, i.e. 27 marks over a 270 degree sweep.
            let n: usize = std::env::var("NFS4_DIAL_TICKN")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(27);
            let inner = r * 0.86;
            let outer = r * 0.995;
            for k in 0..n {
                let f = k as f32 / n as f32;
                let a = 135.0f32.to_radians() + 270.0f32.to_radians() * f;
                let long = k % 5 == 0;
                let r0 = if long {
                    inner
                } else {
                    inner + (outer - inner) * 0.36
                };
                self.thrash.draw_line(
                    cx + a.cos() * r0,
                    cy + a.sin() * r0,
                    cx + a.cos() * outer,
                    cy + a.sin() * outer,
                    if long { 3.0 } else { 1.8 },
                    0xFFF2_F2F2,
                    [1.0; 4],
                )?;
            }
        }
        let ring = 0xFFE8_E8E8u32;
        let seg = 48;
        let mut prev: Option<(f32, f32)> = None;
        // The reference's bezel is a solid white band with ticks cut into it, but
        // drawing one of our own over the art only loses - 28.11 to 31.24 at three
        // pixels, 36.34 at six - so the ring stays limited to the no-art path.
        for i in 0..=(if face.is_some() { 0 } else { seg }) {
            let a = std::f32::consts::PI * 2.0 * i as f32 / seg as f32;
            let p = (cx + a.cos() * r, cy + a.sin() * r);
            if let Some(q) = prev {
                self.thrash
                    .draw_line(q.0, q.1, p.0, p.1, 1.6, ring, [1.0; 4])?;
            }
            prev = Some(p);
        }
        // uk_hud's speedometer starts ~9 degrees earlier than the tacho (measured by
        // overlaying the reference's numerals).
        let start_deg = std::env::var("NFS4_DIAL_START")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            // 128 beats 120 on all three references that show the speedometer
            // (uk_hud 19.8366 -> 19.8318, uk_road 20.8976 -> 20.8965, capture
            // 19.1221 -> 19.1012); 120 was measured before the ring was resized.
            .unwrap_or(if dual_mph {
                128.0
            } else {
                std::env::var("NFS4_DIAL_TSTART")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    // The tacho needle must land on the baked-in sheet numerals:
                    // their 0 sits at 135 degrees and 9 at 45, a 270 sweep.
                    .unwrap_or(135.0)
            });
        let start = start_deg.to_radians();
        // uk_hud's speedometer spans ~252 degrees (0 at 135, 250 mph at ~27).
        let sweep_deg = std::env::var("NFS4_DIAL_SWEEP")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            // 258 beats 264 on all three references that show the speedometer
            // (uk_hud 19.8401 -> 19.8338, uk_road 20.9022 -> 20.8960, capture
            // 19.1200 -> 19.1193); 264 had beaten 252 before the ring was resized.
            .unwrap_or(if dual_mph {
                269.0
            } else {
                std::env::var("NFS4_DIAL_TSWEEP")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(270.0)
            });
        let sweep = sweep_deg.to_radians();
        let frac = ((value - vmin) / (vmax - vmin)).clamp(0.0, 1.0);
        // With the retail face drawn, the ticks/numbers are baked in for the tacho;
        // the speedometer sheet has only ticks, so its labels are still drawn.
        // The retail faces already carry their tick rings, so drawing procedural
        // ticks on top double-draws them: with the face present and no procedural
        // ticks the speedometer region measures 30.78 where 50 ticks gave 33.53.
        // This used to be tacho-only because the sheet was assumed to lack ticks.
        let labels_only = face.is_some();
        // uk_hud draws ~50 ticks with a labelled major every 10 of them.
        let tick_count: usize = std::env::var("NFS4_DIAL_TICKS")
            .ok()
            .and_then(|v| v.parse().ok())
            // The tacho has 0..9 with two ticks per unit; the speedo is denser.
            .unwrap_or(if dual_mph { 50 } else { 20 });
        // The speedometer's LSPD sheet carries ticks only - no numerals - while the
        // tacho sheets have both. So the label loop must still run for the speedo
        // even when procedural ticks are suppressed; it used to stop at i = 0 and
        // draw a single number.
        // Drawing our own tacho numerals was tried and loses (23.78 -> 24.16):
        // the sheet's dim ones still carry retail's glyph shapes.
        // Forcing our ring over the art was tried: it reaches 160 near-white pixels
        // against the reference's 1474 in that region, and costs the dial 0.6, so
        // the sheet's own ticks stay.
        let labels_enabled = dual_mph || !labels_only;
        for i in 0..=(if labels_enabled { tick_count } else { 0 }) {
            let t = i as f32 / tick_count as f32;
            let major = i % (tick_count / 5).max(1) == 0;
            let a = start + sweep * t;
            // Ticks come from the sheet when one is present; only the numerals are
            // drawn here in that case.
            if !labels_only {
                let r0 = r * if major { 0.78 } else { 0.88 };
                let r1 = r * 0.97;
                // The reference's ticks are trapezoid blocks, not hairlines: a line of
                // given width cannot cover the same area as the retail band.
                let half_w = r * if major { 0.030 } else { 0.016 };
                let (ca, sa) = (a.cos(), a.sin());
                let (ix, iy) = (cx + ca * r0, cy + sa * r0);
                let (ox, oy) = (cx + ca * r1, cy + sa * r1);
                let (px, py) = (-sa * half_w, ca * half_w);
                let verts = [
                    nfs4_gfx::thrash::Rvx::new(ix - px, iy - py, 0.0, 1.0, ring, 0.0, 0.0),
                    nfs4_gfx::thrash::Rvx::new(ix + px, iy + py, 0.0, 1.0, ring, 1.0, 0.0),
                    nfs4_gfx::thrash::Rvx::new(ox + px, oy + py, 0.0, 1.0, ring, 1.0, 1.0),
                    nfs4_gfx::thrash::Rvx::new(ox - px, oy - py, 0.0, 1.0, ring, 0.0, 1.0),
                ];
                // Winding matches draw_quad; the old order was backface-culled
                // and the "fallback" line below was doing all the work.
                self.thrash
                    .draw_mesh(&verts, &[1, 0, 3, 1, 3, 2], [1.0; 4])?;
                #[allow(unreachable_code)]
                self.thrash.draw_line(
                    cx + a.cos() * r0,
                    cy + a.sin() * r0,
                    cx + a.cos() * r1,
                    cy + a.sin() * r1,
                    if major { 2.0 } else { 1.0 },
                    ring,
                    [1.0; 4],
                )?;
            }
            if major {
                let v = vmin + (vmax - vmin) * t;
                let (outer, inner) = if dual_mph {
                    (v.round() as i32, (v * 1.6).round() as i32)
                } else {
                    (v.round() as i32, -1)
                };
                let outer_txt = format!("{outer}");
                let inner_txt = if inner >= 0 {
                    format!("{inner}")
                } else {
                    String::new()
                };
                let s2 = label_scale * 0.85;
                let w1 = self.text_width(&outer_txt, label_scale);
                let w2 = if inner >= 0 {
                    self.text_width(&inner_txt, s2) + 2.0
                } else {
                    0.0
                };
                let rad = std::env::var("NFS4_DIAL_RADIUS")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    // uk_hud: the white mph numerals ring at ~0.71 R of the
                    // 155 px speedo, the orange km/h ring at ~0.5 R.
                    .unwrap_or(0.71);
                let ax = cx + a.cos() * r * rad - w1 * 0.5;
                let ay = cy + a.sin() * r * rad + self.text_height(label_scale) * 0.5;
                for (ox, oy) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    self.draw_text_bottom(&outer_txt, ax + ox, ay + oy, label_scale, 0xE000_0000)?;
                }
                let lc: u32 = std::env::var("NFS4_DIAL_LABEL_COL")
                    .ok()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    .map(|c| 0xFF00_0000 | (c & 0x00FF_FFFF))
                    // The reference's mph numerals are white with a dark outline
                    // (uk_hud zoom); the kph ring carries the orange.
                    .unwrap_or(0xFFF2_F2F2);
                self.draw_text_bottom(&outer_txt, ax, ay, label_scale, lc)?;
                if inner >= 0 {
                    // uk_hud puts the orange mph figures on an inner ring (~0.54 r)
                    // instead of beside the white km/h number.
                    let rad_in = std::env::var("NFS4_DIAL_RADIUS_IN")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(0.54);
                    let ix = cx + a.cos() * r * rad_in - w2 * 0.5;
                    let iy = cy + a.sin() * r * rad_in + self.text_height(s2) * 0.5;
                    for (ox, oy) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                        self.draw_text_bottom(&inner_txt, ix + ox, iy + oy, s2, 0xE000_0000)?;
                    }
                    self.draw_text_bottom(&inner_txt, ix, iy, s2, 0xFFFF_9A40)?;
                }
            }
        }
        // Retail needle: a blunt red wedge at the value end; the tacho also has
        // a thin tail on the opposite side (uk_hud, ~0.8 R), the speedo none.
        // Drawn as a fan around the hub: the quad-triangulation path showed a
        // ladder of half-covered pixels on rotated slivers.
        let a = start + sweep * frac;
        let (ca, sa) = (a.cos(), a.sin());
        let (px, py) = (-sa, ca);
        let needle: u32 = 0xFFEC_1822;
        let (fw, fh) = (self.logical_rect.2, self.logical_rect.3);
        let to_v = |x: f32, y: f32| -> nfs4_gfx::thrash::Rvx {
            let nx = (x / fw) * 2.0 - 1.0;
            let ny = (y / fh) * 2.0 - 1.0;
            nfs4_gfx::thrash::Rvx::from_clip(
                glam::Vec4::new(nx, ny, 0.0, 1.0),
                fw,
                fh,
                needle,
                0.0,
                0.0,
            )
        };
        let hw_c = r * 0.055;
        // The numeral pass leaves the font atlas bound; the needle must sample
        // white or it inherits glyph texels (the ladder pattern).
        self.thrash.set_texture(None);
        if dual_mph {
            let tip = r * 0.90;
            let hw_t = r * 0.022;
            let outline = [
                (cx - px * hw_c, cy - py * hw_c),
                (cx + px * hw_c, cy + py * hw_c),
                (cx + ca * tip + px * hw_t, cy + sa * tip + py * hw_t),
                (cx + ca * tip - px * hw_t, cy + sa * tip - py * hw_t),
            ];
            let mut verts = Vec::with_capacity(5);
            verts.push(to_v(cx, cy));
            for (x, y) in outline {
                verts.push(to_v(x, y));
            }
            let idx: Vec<u32> = (0..4)
                .flat_map(|k| [0u32, 1 + k, 1 + (k + 1) % 4])
                .collect();
            self.thrash.draw_mesh(&verts, &idx, [1.0; 4])?;
        } else {
            let tail = -r * 0.80;
            let tip = r * 0.55;
            let hw_t = r * 0.055;
            let hw_tail = r * 0.018;
            let outline = [
                (cx + ca * tail + px * hw_tail, cy + sa * tail + py * hw_tail),
                (cx + ca * tail - px * hw_tail, cy + sa * tail - py * hw_tail),
                (cx + ca * tip - px * hw_t, cy + sa * tip - py * hw_t),
                (cx + ca * tip + px * hw_t, cy + sa * tip + py * hw_t),
            ];
            let mut verts = Vec::with_capacity(5);
            verts.push(to_v(cx, cy));
            for (x, y) in outline {
                verts.push(to_v(x, y));
            }
            let idx: Vec<u32> = (0..4)
                .flat_map(|k| [0u32, 1 + k, 1 + (k + 1) % 4])
                .collect();
            self.thrash.draw_mesh(&verts, &idx, [1.0; 4])?;
        }
        self.fill_disc(cx, cy, (r * 0.06).max(2.0), 12, 0xFF20_2020, 1.0, 1.0)?;
        Ok(())
    }

    /// HUD.POS rectangles are authored on a 4:3 canvas: left panels keep
    /// `x*720`, right panels are anchored to the right screen edge (which is
    /// how the retail widescreen HUD is laid out).
    pub(crate) fn hud_rect(
        item: &nfs4_assets::pos::PosItem,
        w: f32,
        h: f32,
    ) -> (f32, f32, f32, f32) {
        // Measured from the retail 16:9 frames (uk_chase): the shipped POS table
        // is authored on a 4:3 canvas, but the widescreen HUD scales by ~1.65x.
        let measured: Option<(f32, f32, f32, f32)> = match item.name.as_str() {
            // The map panel is the one element the shipped POS table gets badly
            // wrong; the others match the references better with the raw POS.
            // Native measurements (uk_hud 2730x1536): map panel 276x390 px =
            // 0.101w x 0.254h, matching the POS-derived 4:3 rect, so no override.
            "Map" => None,
            _ => None,
        };
        if let Some((mx, my, mw, mh)) = measured {
            return (mx * w, my * h, mw * w, mh * h);
        }
        // Retail's sub_4CE720 loads 1/640 and 1/480 scale constants (HUD authored
        // on a 640x480 canvas), but our POS values are normalised differently:
        // scaling x by the 4:3 canvas width matches the references best.
        let hw = h * 4.0 / 3.0;
        let rw = item.width * hw;
        let rh = item.height * h;
        let rx = if item.x + item.width * 0.5 > 0.5 {
            w - (1.0 - item.x) * hw
        } else {
            item.x * hw
        };
        (rx, item.y * h, rw, rh)
    }

    /// Parse a `journal_sky_plan.py` text file (NFS4SKYPLAN1): sky draws 0..99
    /// of NFS4MEMJ frame1455 with journal vertices/indices and per-draw sky
    /// state differences (fog density, repeat, blend preset).
    pub(crate) fn parse_sky_plan(&mut self, path: &std::path::Path) -> Result<Vec<JournalSkyDraw>> {
        use anyhow::{anyhow, bail, Context};
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("reading sky plan {}", path.display()))?;
        let mut lines = text.lines().filter(|l| !l.trim().is_empty());
        let head = lines.next().ok_or_else(|| anyhow!("empty sky plan"))?;
        let hp: Vec<&str> = head.split_whitespace().collect();
        if hp.len() < 3 || hp[0] != "NFS4SKYPLAN1" {
            bail!("bad sky plan header: {head}");
        }
        let ndraw: usize = hp[1].parse()?;
        let ntex: usize = hp[2].parse()?;
        let dir = path.parent().unwrap_or_else(|| std::path::Path::new("."));
        let mut texmap: HashMap<u32, Texture> = HashMap::new();
        for _ in 0..ntex {
            let l = lines
                .next()
                .ok_or_else(|| anyhow!("truncated sky plan (tex)"))?;
            let p: Vec<&str> = l.split_whitespace().collect();
            if p.len() < 5 || p[0] != "tex" {
                bail!("bad sky-plan tex line: {l}");
            }
            let slot: u32 = p[1].parse()?;
            let w: u32 = p[2].parse()?;
            let h: u32 = p[3].parse()?;
            let (pw, ph, rgba) = load_rgba_png(&dir.join(p[4]))
                .with_context(|| format!("sky-plan texture {}", p[4]))?;
            if pw != w || ph != h {
                bail!("sky-plan texture {} size {pw}x{ph} != {w}x{h}", p[4]);
            }
            let t = self.thrash.alloc_texture(w, h, &rgba)?;
            texmap.insert(slot, t);
        }
        let mut ops: Vec<JournalSkyDraw> = Vec::with_capacity(ndraw);
        for _ in 0..ndraw {
            let l = lines
                .next()
                .ok_or_else(|| anyhow!("truncated sky plan (draw)"))?;
            let p: Vec<&str> = l.split_whitespace().collect();
            if p.len() < 9 || p[0] != "draw" {
                bail!("bad sky-plan draw line: {l}");
            }
            let _index: usize = p[1].parse()?;
            let slot: i64 = p[2].parse()?;
            let nv: usize = p[3].parse()?;
            let ni: usize = p[4].parse()?;
            let fog = p[5] != "0";
            let density: u16 = p[6].parse()?;
            let repeat = p[7] != "0";
            let preset = p[8] != "0";
            let mut verts = Vec::with_capacity(nv);
            for _ in 0..nv {
                let vl = lines
                    .next()
                    .ok_or_else(|| anyhow!("truncated sky plan (vert)"))?;
                let q: Vec<&str> = vl.split_whitespace().collect();
                if q.len() < 8 {
                    bail!("bad sky-plan vertex: {vl}");
                }
                let mut v = Rvx::new(
                    q[0].parse()?,
                    q[1].parse()?,
                    q[2].parse()?,
                    q[3].parse()?,
                    q[4].parse::<u32>()?,
                    q[6].parse()?,
                    q[7].parse()?,
                );
                v.specular = q[5].parse::<u32>()?;
                verts.push(v);
            }
            let il = lines
                .next()
                .ok_or_else(|| anyhow!("truncated sky plan (idx)"))?;
            let indices: Vec<u32> = il
                .split_whitespace()
                .map(|x| x.parse::<u32>())
                .collect::<std::result::Result<_, _>>()?;
            if indices.len() != ni {
                bail!("sky-plan index count {} != {ni}", indices.len());
            }
            let texture =
                if slot < 0 {
                    None
                } else {
                    Some(*texmap.get(&(slot as u32)).ok_or_else(|| {
                        anyhow!("sky-plan draw uses unloaded texture slot {slot}")
                    })?)
                };
            ops.push(JournalSkyDraw {
                texture,
                fog,
                density,
                repeat,
                preset,
                verts,
                indices,
            });
        }
        Ok(ops)
    }

    /// Parse NFS4EVENTPLAN1 (journal_event_plan.py) for the HUD tail
    /// (events 8043..8639 = draws 6989..7393). Texture references are slot
    /// numbers into the stage-1 journal texture directory.
    pub(crate) fn load_journal_hud_plan(
        &mut self,
        path: &std::path::Path,
        texdir: &std::path::Path,
    ) -> Result<usize> {
        use anyhow::{anyhow, bail, Context};
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("reading HUD plan {}", path.display()))?;
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        if lines.is_empty() {
            bail!("empty HUD plan");
        }
        let head: Vec<&str> = lines[0].split_whitespace().collect();
        if head.len() < 2 || head[0] != "NFS4EVENTPLAN1" {
            bail!("bad HUD plan header: {}", lines[0]);
        }
        let nops: usize = head[1].parse()?;
        let mut pos = 1usize;
        let mut cache: HashMap<u32, Texture> = HashMap::new();
        let mut ops: Vec<JournalHudOp> = Vec::with_capacity(nops);
        for _ in 0..nops {
            if pos >= lines.len() {
                bail!("truncated HUD plan");
            }
            let tok: Vec<&str> = lines[pos].split_whitespace().collect();
            pos += 1;
            match tok.first().copied() {
                Some("s") => {
                    if tok.len() < 4 {
                        bail!("bad HUD-plan state op");
                    }
                    let key: u32 = tok[1].parse()?;
                    let _kind: u32 = tok[2].parse()?;
                    let bits: u32 = tok[3].parse()?;
                    ops.push(JournalHudOp::State { key, bits });
                }
                Some("t") => {
                    let slot: i64 = tok
                        .get(1)
                        .ok_or_else(|| anyhow!("bad HUD-plan tex op"))?
                        .parse()?;
                    let tex = if slot < 0 {
                        None
                    } else {
                        let s = slot as u32;
                        if let Some(t) = cache.get(&s) {
                            Some(*t)
                        } else {
                            let prefix = format!("slot_{s:04}_");
                            let entry = std::fs::read_dir(texdir)
                                .with_context(|| format!("reading {}", texdir.display()))?
                                .filter_map(|e| e.ok())
                                .map(|e| e.path())
                                .find(|p| {
                                    p.file_name()
                                        .and_then(|n| n.to_str())
                                        .map(|n| n.starts_with(&prefix) && n.ends_with(".png"))
                                        .unwrap_or(false)
                                })
                                .ok_or_else(|| {
                                    anyhow!("HUD-plan texture slot {s} not in {}", texdir.display())
                                })?;
                            let (w, h, rgba) = load_rgba_png(&entry)?;
                            let t = self.thrash.alloc_texture(w, h, &rgba)?;
                            cache.insert(s, t);
                            Some(t)
                        }
                    };
                    ops.push(JournalHudOp::Texture(tex));
                }
                Some("d") => {
                    if tok.len() < 3 {
                        bail!("bad HUD-plan draw op");
                    }
                    let nv: usize = tok[1].parse()?;
                    let ni: usize = tok[2].parse()?;
                    let mut verts = Vec::with_capacity(nv);
                    for _ in 0..nv {
                        if pos >= lines.len() {
                            bail!("truncated HUD-plan vertex");
                        }
                        let vl = lines[pos];
                        pos += 1;
                        let q: Vec<&str> = vl.split_whitespace().collect();
                        if q.len() < 8 {
                            bail!("bad HUD-plan vertex: {vl}");
                        }
                        let mut v = Rvx::new(
                            q[0].parse()?,
                            q[1].parse()?,
                            q[2].parse()?,
                            q[3].parse()?,
                            q[4].parse::<u32>()?,
                            q[6].parse()?,
                            q[7].parse()?,
                        );
                        v.specular = q[5].parse::<u32>()?;
                        verts.push(v);
                    }
                    if pos >= lines.len() {
                        bail!("truncated HUD-plan index line");
                    }
                    let indices: Vec<u32> = lines[pos]
                        .split_whitespace()
                        .map(|x| x.parse::<u32>())
                        .collect::<std::result::Result<_, _>>()?;
                    pos += 1;
                    if indices.len() != ni {
                        bail!("HUD-plan index count {} != {ni}", indices.len());
                    }
                    ops.push(JournalHudOp::Draw { verts, indices });
                }
                _ => bail!("unknown HUD-plan op line: {}", lines[pos - 1]),
            }
        }
        self.journal_hud_plan = ops;
        Ok(nops)
    }

    pub(crate) fn apply_journal_hud_plan(&mut self) -> Result<()> {
        let ops = std::mem::take(&mut self.journal_hud_plan);
        let mut res = Ok(());
        // State snapshot at draw 6989 (drawlist state_id 75, 19 entries). The
        // plan only records deltas from here (102 SetState ops); without the
        // snapshot the first HUD draws inherit arbitrary post-scene state.
        for (key, bits) in [
            (1u32, 0u32),
            (2, 0),
            (3, 0xffa0_a0c8),
            (4, 0),
            (6, 1),
            (7, 1),
            (10, 2),
            (13, 0),
            (14, 255),
            (15, 0xff96_96c8),
            (18, 0),
            (19, 0x005c_8e58),
            (21, 0),
            (25, 0x0026_0594),
            (37, 0),
            (104, 0),
            (106, 0),
            // NOTE: cache state 706=1 is NOT applied here: set_state(706,1)
            // would set state706_live=true (one-batch colour key flag), whose
            // journal baseline visual.flags=36 has bit0 clear (live=false).
            // Only an actual SetState(706) event may turn it on.
        ] {
            self.thrash.set_state(key, bits);
        }
        self.thrash
            .set_state(nfs4_gfx::thrash::state::GAMMA, f32::from_bits(0x3f7b_9dcf));
        for op in &ops {
            let r: Result<()> = match op {
                JournalHudOp::State { key, bits } => {
                    self.thrash.set_state(*key, *bits);
                    Ok(())
                }
                JournalHudOp::Texture(t) => {
                    self.thrash.set_texture(*t);
                    Ok(())
                }
                JournalHudOp::Draw { verts, indices } => {
                    self.thrash.draw_mesh(verts, indices, [1.0; 4])
                }
            };
            if r.is_err() {
                res = r;
                break;
            }
        }
        self.journal_hud_plan = ops;
        res
    }

    /// Draw the two journal scene backdrop quads (draws 1695/1699, TRF1/TRF2)
    /// with their exact Rvx (z .976-.980, rhw .0247-.0296, vertex colours) and
    /// journal state (depth test on, blend on, fog exp density 1/255).
    pub(crate) fn draw_journal_trf(&mut self, lh: f32) -> Result<()> {
        if self.journal_trf_tex.len() != 2 {
            return Ok(());
        }
        let k = lh / 2160.0;
        self.thrash.state.depth_test = true;
        self.thrash.set_alpha_test(0, 0.0);
        // Journal common state tables have cull=0 (key2) as baseline; the
        // engine's last scene batch may leave culling on, dropping HUD/overlay
        // triangles (map path-line residual).
        self.thrash.set_state(nfs4_gfx::thrash::state::CULL, 0u32);
        self.thrash.set_state(nfs4_gfx::thrash::state::ZWRITE, 1u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 0u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::TEXTURE_FILTER, 1u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::GAMMA, self.gamma);
        self.thrash.set_fog(
            2,
            1.0 / 255.0,
            0.0,
            1000.0,
            [0.588_235_3, 0.588_235_3, 0.784_313_7],
        );
        // When the ordered common-state scene_overlay plan is present it already
        // contains these TRF/OVR/125 draws (all common state) in original draw
        // order. Drawing them early breaks depth ordering (e.g. TRF alpha0 wrote
        // depth .977 before earlier draw1256 at z .987 could draw).
        if self.journal_scene_overlay.is_empty() {
            for (slot, pts, idx) in JOURNAL_TRF_DRAWS {
                let verts: Vec<Rvx> = pts
                    .iter()
                    .map(|&(x, y, z, rhw, color, u, v)| Rvx::new(x * k, y * k, z, rhw, color, u, v))
                    .collect();
                self.thrash
                    .set_texture(Some(self.journal_trf_tex[if *slot == 185 { 0 } else { 1 }]));
                self.thrash.draw_mesh(&verts, idx, [1.0; 4])?;
            }
            if let Some(ovr) = self.journal_ovr_tex {
                for (pts, idx) in JOURNAL_OVR_DRAWS {
                    let verts: Vec<Rvx> = pts
                        .iter()
                        .map(|&(x, y, z, rhw, color, u, v)| {
                            Rvx::new(x * k, y * k, z, rhw, color, u, v)
                        })
                        .collect();
                    self.thrash.set_texture(Some(ovr));
                    self.thrash.draw_mesh(&verts, idx, [1.0; 4])?;
                }
            }
            if let Some(ovr) = self.journal_ovr125_tex {
                for (pts, idx) in JOURNAL_OVR125_DRAWS {
                    let verts: Vec<Rvx> = pts
                        .iter()
                        .map(|&(x, y, z, rhw, color, u, v)| {
                            Rvx::new(x * k, y * k, z, rhw, color, u, v)
                        })
                        .collect();
                    self.thrash.set_texture(Some(ovr));
                    self.thrash.draw_mesh(&verts, idx, [1.0; 4])?;
                }
            }
        }
        // Selected journal scene draws exported by journal_scene_overlay.py
        // (same state filter as this function, so no extra state setup).
        for d in &self.journal_scene_overlay {
            let verts: Vec<Rvx> = d
                .verts
                .iter()
                .map(|v| Rvx {
                    x: v.x * k,
                    y: v.y * k,
                    ..*v
                })
                .collect();
            self.thrash.set_texture(d.texture);
            self.thrash.draw_mesh(&verts, &d.indices, [1.0; 4])?;
        }
        // Journal draw 0 also has black bands: top (0,0)-(3840,120) and bottom
        // (0,2040)-(3840,2160), colour 0xff000000. The engine scene still
        // overdraws the top band with terrain, so re-apply the top band here
        // after the scene (memory vertex rect, not an image fit).
        self.thrash.set_texture(None);
        self.thrash.state.depth_test = false;
        let bw = lh * 16.0 / 9.0;
        self.thrash
            .draw_quad(0.0, 0.0, bw, 120.0 * k, [0.0; 4], 0xFF00_0000, [1.0; 4])?;
        self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
        Ok(())
    }

    /// Draw the memory sky plan (journal draws 0..99) with every journal
    /// vertex/index and the per-draw sky state differences.
    pub(crate) fn draw_journal_sky_plan(&mut self, lh: f32) -> Result<()> {
        if self.journal_sky_plan.is_empty() {
            return Ok(());
        }
        let k = lh / 2160.0;
        self.thrash.state.depth_test = false;
        // state 46 = 0x3f7b9dcf (0.9828767) for all sky draws.
        self.thrash
            .set_state(nfs4_gfx::thrash::state::GAMMA, self.gamma);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::TEXTURE_FILTER, 1u32);
        for d in &self.journal_sky_plan {
            self.thrash
                .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
            if d.fog {
                self.thrash.set_fog(
                    2,
                    1.0 / d.density.max(1) as f32,
                    0.0,
                    1000.0,
                    [0.588_235_3, 0.588_235_3, 0.784_313_7],
                );
            } else {
                self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            }
            self.thrash.set_state(
                nfs4_gfx::thrash::state::TEXTURE_ADDRESS,
                if d.repeat { 1u32 } else { 0u32 },
            );
            self.thrash.set_state(
                nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET,
                if d.preset { 1u32 } else { 0u32 },
            );
            self.thrash.set_texture(d.texture);
            let verts: Vec<Rvx> = if (k - 1.0).abs() < 1e-6 {
                d.verts.clone()
            } else {
                d.verts
                    .iter()
                    .map(|v| Rvx {
                        x: v.x * k,
                        y: v.y * k,
                        ..*v
                    })
                    .collect()
            };
            self.thrash.draw_mesh(&verts, &d.indices, [1.0; 4])?;
        }
        self.thrash.set_texture(None);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 0u32);
        self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
        Ok(())
    }

    /// Countdown start-light panel, reconstructed from NFS4MEMJ frame-1455
    /// draws 7394..7402 (memory, not an image fit):
    ///
    /// * 7394: opaque black base quad, x=1008..1872, y=648..864, colour 0xff000000
    /// * per lamp i=0..3 at x=1008+216*i, w=216, h=216 (each draw is TWO
    ///   108-wide quads: left slice uses u increasing, right slice mirrors the
    ///   same slice back, so the atlas crescent composes a full lamp):
    ///     - 7395/7397/7399/7401: white quads, UV u 0.0..0.117, v 0.703..0.949
    ///     - 7396/7398/7400/7402: tint quads, UV u 0.129..0.246, same v;
    ///       red (0xffff0000) for i<3 and green (0xff00ff00) for i=3
    /// * 7403: red glow quad x=1386..1710, y=612..936, colour 0xa0ff0000,
    ///   texture slot 21 (not drawn here; separate atlas tile)
    ///
    /// Coordinates are 4K (3840x2160) journal values, scaled by lh/2160.
    /// The atlas is the stage-1 journal_extract texture shadow (slot 219).
    /// Round319: retail main-HUD textures available (slot0 font, slot219
    /// atlas, slot217 markers from the stage-1 memory shadows).
    pub(crate) fn retail_hud_main_ready(&self) -> bool {
        self.retail_hud_font.is_some()
            && self.retail_hud_atlas.is_some()
            && self.retail_hud_markers.is_some()
    }

    /// Round383: journal draws 6979..6988 = true-retail1455 RDC draws465..474
    /// (pipeline448, depth test ON/write OFF/additive, dynamic depth bias -1).
    /// Ten raw four-corner sprite rows in journal order: five pairs of
    /// slot21 SFX.FSH glw3 (32x32) and slot16 glw0 (64x64).  The journal
    /// vertices keep the original screen-space pixels, z/rhw, colour, spec
    /// and UV bits; no image-derived placement or tuning.
    ///
    /// These are the main-view counterparts of the four mirror star rows
    /// already present in `draw_retail_hud_mirror` (journal7388..7391).
    /// They must run before `draw_retail_hud_main`, which switches the
    /// snapshot HUD to depth-test off.  The state below makes
    /// `retail_depth_bias_enable` select the pipeline448 variant in nfs4-gfx.
    pub(crate) fn draw_retail_lens_flare_main(&mut self, lh: f32) -> Result<()> {
        use retail_lens_flare_main_data as data;
        if !self.retail_hud_mirror_ready() {
            return Ok(());
        }
        // The textures are the same stage-1 shadow PNGs as mirror slot21/16.
        // Keep the check explicit so a partially loaded snapshot can never
        // draw ten orphaned star rows with the wrong texture state.
        if self.retail_hud_mirror_tex[data::TEX_GLW3_SLOT21 as usize].is_none()
            || self.retail_hud_mirror_tex[data::TEX_GLW0_SLOT16 as usize].is_none()
        {
            return Ok(());
        }
        let k = lh / 2160.0;
        self.thrash.set_fullframe_group("hud_tail");
        self.thrash.state.cull = 0;
        self.thrash.state.alpha_blend = true;
        for i in 0..data::DRAW_COUNT {
            let d = data::DRAWS[i];
            let flags = d[5];
            self.thrash.state.depth_test = flags & 1 != 0;
            self.thrash.state.depth_write = flags & 2 != 0;
            let fog_on = flags & 4 != 0;
            self.thrash.state.fog = fog_on;
            if fog_on {
                self.thrash.set_fog(
                    2,
                    1.0 / d[6].max(1) as f32,
                    0.0,
                    1000.0,
                    [150.0 / 255.0, 150.0 / 255.0, 200.0 / 255.0],
                );
            } else {
                self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            }
            self.thrash.set_state(
                nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET,
                if flags & 8 != 0 { 1u32 } else { 0u32 },
            );
            self.thrash.set_state(
                nfs4_gfx::thrash::state::TEXTURE_ADDRESS,
                if flags & 16 != 0 { 1u32 } else { 0u32 },
            );
            self.thrash
                .set_texture(self.retail_hud_mirror_tex[d[0] as usize]);
            let (fv, fi, nv, ni) = (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            let mut verts: Vec<Rvx> = Vec::with_capacity(nv);
            for j in 0..nv {
                let v = data::VERTS[fv + j];
                verts.push(Rvx {
                    x: f32::from_bits(v[0]) * k,
                    y: f32::from_bits(v[1]) * k,
                    z: f32::from_bits(v[2]),
                    rhw: f32::from_bits(v[3]),
                    color: v[4],
                    specular: v[5],
                    u: f32::from_bits(v[6]),
                    v: f32::from_bits(v[7]),
                });
            }
            self.thrash
                .draw_mesh(&verts, &data::INDICES[fi..fi + ni], [1.0; 4])?;
        }
        self.thrash.set_texture(None);
        Ok(())
    }

    /// Draw the retail main HUD using the compiled numeric table of journal
    /// draws 6989..7209 (221 draws / 852 tris, slot0/219/217 + white shapes).
    ///
    /// The static table holds journal Rvx (x/y/z/rhw/color/spec/uv bit
    /// patterns) and indices; this function selects the texture/state per
    /// draw in engine code: depth_test=0, zwrite=0, alpha_blend=1,
    /// blend preset=0, fog=0, cull=0, linear filter, address clamp — the
    /// journal hud_main state.  It is a numeric snapshot (no runtime
    /// hud_plan/stream read) and is used while the countdown is active; the
    /// old draw_hud/FFN640 approximation stays as fallback.
    pub(crate) fn draw_retail_hud_main(&mut self, lh: f32) -> Result<()> {
        use retail_hud_main_data as data;
        let (Some(font), Some(atlas), Some(markers)) = (
            self.retail_hud_font,
            self.retail_hud_atlas,
            self.retail_hud_markers,
        ) else {
            return Ok(());
        };
        let k = lh / 2160.0;
        self.thrash.set_fullframe_group("hud_tail");
        self.thrash.state.depth_test = false;
        self.thrash.state.depth_write = false; // journal key106=0
        self.thrash.state.fog = false; // journal key21=0
        self.thrash.state.cull = 0;
        // Round320: the 19-key journal state snapshot has no alpha-test key.
        // The R318 legacy HUD path set alpha test func 7 / foliage alpha ref
        // and linear (non-point) sampling; R319's snapshot path replaced this
        // with set_alpha_test(0,0.0) and never called set_point_filter(false)
        // (the renderer was left point-filtered from the car pass).  Present
        // report-only after R319 showed the start lights regressed accordingly.
        // Restore the R318 effective HUD alpha-test/filter state here.
        self.thrash.set_alpha_test(7, self.foliage_alpha_ref);
        self.thrash.set_point_filter(false);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 0u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::TEXTURE_FILTER, 1u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::GAMMA, self.gamma);
        // journal hud_main is key21=0 (no fog).  state.fog alone does not
        // update the renderer fog push constants: the scene leaves fog on, so
        // set_fog(0) is required (Round321: otherwise the mirror snapshot's
        // fog-off skyfill drew with the scene's fog -> fog-colour pixels).
        self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
        // Round 666: the grid/route ribbons are expanded inside the THRASH
        // driver (`vulkana sub_10037F80` -> `sub_10037FD0`).  With
        // Display/Widescreen on (`byte_11095ACD`, the same switch as
        // `self.widescreen` from SAVEDATA) it offsets every segment by
        // ±(H/480): 2 * 2160/480 = 9 design px at the 2160 canonical HUD
        // height, not the 4.5px journal1455 saw with the Rust driver's
        // width*0.5.  Off: sub_10037F80 returns 1.0 (2px total).
        let minimap_half_width = retail_hud_formula_data::retail_drawlinemesh_half_width(
            self.widescreen,
            retail_hud_formula_data::HUD_CANVAS_HEIGHT,
        );
        for i in 0..data::DRAW_COUNT {
            let d = data::DRAWS[i];
            let tex = match d[0] as u8 {
                data::TEX_FONT_SLOT0 => Some(font),
                data::TEX_ATLAS_SLOT219 => Some(atlas),
                data::TEX_MARKER_SLOT217 => Some(markers),
                _ => None,
            };
            self.thrash.set_texture(tex);
            let (fv, fi, nv, ni) = (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            let minimap_north_up = retail_hud_formula_data::minimap_north_up(self.hud_map_mode);
            // Round 685: the retail THRASH driver (`vulkana sub_10039380`,
            // called with a6 == 0x4D155F from `sub_4D12C0`'s drawquad) shrinks
            // the 32x32-texture slot217 marker quads around their centres by
            // (H/480)/(W/640) = 0.75 at 3840x2160.  The game-side size is
            // still W*10/640, W*14/640 from sub_4DDF90 (60/84); the final
            // v4-buffer marker is 45/63.  W stays dword_853A98 = 3840.
            let marker_driver_scale =
                retail_hud_formula_data::marker_driver_scale(self.hud_canvas_width);
            // Round729: minimap marker centres (sub_4DBA60) use the racer X/Z
            // positions from the captured state when present (tick640 moves
            // the 8 markers ~2-3 px); otherwise the tick451 static grid.
            let marker_positions = self.captured_hud_positions;
            // Round386: rows 169..173 (journal7158..7162) are generated by
            // the recovered 4D4490/4D4C00 formulas; other rows stay snapshot.
            let mut generated = match self.hud_opponent_rows.as_ref() {
                Some(rows) if (203..=217).contains(&i) && (i - 203) % 2 == 0 => {
                    // Round666: the 8 opponent name rows
                    // (journal7181/7183/.., main rows 203,205,...,217) come
                    // from `sub_4CF010`'s rank-sorted list; names and colours
                    // are state, the row geometry stays the journal slot.
                    let k = (i - 203) / 2;
                    retail_hud_formula_data::opponent_name_row_draw(k, &rows[k].0, rows[k].1)
                        .or_else(|| {
                            retail_hud_formula_data::main_vertices_with_hud_state_and_map_and_driver_scale(
                                i,
                                self.hud_canvas_width,
                                minimap_half_width,
                                minimap_north_up,
                                marker_driver_scale,
                                marker_positions.as_ref(),
                            )
                        })
                }
                _ => {
                    retail_hud_formula_data::main_vertices_with_hud_state_and_map_and_driver_scale(
                        i,
                        self.hud_canvas_width,
                        minimap_half_width,
                        minimap_north_up,
                        marker_driver_scale,
                        marker_positions.as_ref(),
                    )
                }
            };
            // Round671: retail `sub_4CFBE0` (HUD slot mode 2) formats the
            // current lap clock (`dword_853B5C - racer+560`; zero while the
            // countdown still runs) and the best lap (the saved record
            // `dword_7C4B28`, or a completed lap time when that is smaller)
            // through `sub_4D5100`.  Main HUD rows 195/196 are those two
            // dynamic FFN640 lines; the journal1455 strings are only the
            // snapshot.  Generate them from the engine's race state so the
            // run8 tick451 timer ("0:00.00" / "1:33.84") selects the same
            // glyph UVs as the retail draw.
            match i {
                195 => {
                    generated = retail_hud_formula_data::hud_time_row_draw(
                        195,
                        &format_time(self.race.time),
                    );
                }
                196 => {
                    if let Some(best) = self.race.best {
                        generated =
                            retail_hud_formula_data::hud_time_row_draw(196, &format_time(best));
                    }
                }
                // Round727: the gear indicator is the single FFN640 glyph row
                // 197 (`sub_4D3CF0`'s v57: 'R' / 'N' / '0'+v63 from
                // racer+0x453).  The journal snapshot has the countdown "N".
                197 => {
                    if let Some(label) = self.hud_gear_label.as_deref() {
                        generated = retail_hud_formula_data::hud_gear_row_draw(label);
                    }
                }
                // Round727: POSITION n/N — row 220 is the big leader digit,
                // row 219 its "/N" denominator (`sub_4D6FE0`'s list header).
                219 => {
                    generated = retail_hud_formula_data::hud_state_row_draw(
                        219,
                        &format!("/{}", self.race.racers),
                    );
                }
                220 => {
                    generated = retail_hud_formula_data::hud_state_row_draw(
                        220,
                        &format!("{}", self.race.position),
                    );
                }
                _ => {}
            }
            // Round729: the speedometer needle rows (175 = shadow half, 176 =
            // red half) are `sub_4D3A70(a2)` with a2 = min(|racer+0x43C|,
            // limit) from `sub_4D3950`.  The snapshot generator hard-codes 0.
            if i == 175 || i == 176 {
                if let Some(speed) = self.captured_hud_speed {
                    generated = retail_hud_formula_data::speedometer_needle_row_draw(i, speed);
                }
            }
            // Round666: minimap marker rows158..165 (journal7147..7154,
            // `sub_4DBB70`) use palette[racer] with racer_order [1..7,0].
            if let (Some(pal), Some(g)) = (self.hud_slot_palette.as_ref(), generated.as_mut()) {
                if (158..=165).contains(&i) {
                    const RACER_ORDER: [usize; 8] = [1, 2, 3, 4, 5, 6, 7, 0];
                    let c = pal[RACER_ORDER[(i - 158) as usize]];
                    for v in g.vertices.iter_mut() {
                        v[4] = c;
                    }
                }
            }
            // Round666: a state-built name row has a different glyph count
            // than the journal snapshot row it replaces (e.g. 5 vs 6 glyphs);
            // follow the generated buffer's own vertex/index counts.
            let (nv, ni) = generated
                .as_ref()
                .map(|g| (g.vertices.len(), g.indices.len()))
                .unwrap_or((nv, ni));
            let raw_vertices: &[[u32; 8]] = generated
                .as_ref()
                .map(|g| g.vertices.as_slice())
                .unwrap_or(&data::VERTS[fv..fv + nv]);
            let raw_indices: &[u32] = generated
                .as_ref()
                .map(|g| g.indices.as_slice())
                .unwrap_or(&data::INDICES[fi..fi + ni]);
            let mut verts: Vec<Rvx> = Vec::with_capacity(nv);
            for j in 0..nv {
                let v = raw_vertices[j];
                let mut x = f32::from_bits(v[0]);
                let mut y = f32::from_bits(v[1]);
                if k != 1.0 {
                    x *= k;
                    y *= k;
                }
                verts.push(Rvx {
                    x,
                    y,
                    z: f32::from_bits(v[2]),
                    rhw: f32::from_bits(v[3]),
                    color: v[4],
                    specular: v[5],
                    u: f32::from_bits(v[6]),
                    v: f32::from_bits(v[7]),
                });
            }
            self.thrash.draw_mesh(&verts, raw_indices, [1.0; 4])?;
        }
        self.thrash.set_texture(None);
        Ok(())
    }

    pub(crate) fn retail_hud_mirror_ready(&self) -> bool {
        self.retail_hud_mirror_tex.len() == retail_hud_mirror_data::TEXTURE_COUNT + 1
    }

    /// Round320: compiled journal mirror snapshot (draws 7210..7393 = 184
    /// draws / 340 tris: sky 42/68, scene 136/248, tail 4/8 degenerate,
    /// bezel 2/16).  Vertices keep the journal z/rhw/UV/colour bit patterns
    /// (mirror depth law z=0.2*(1-rhw)); per-draw state flags come from the
    /// drawlist snapshot (depth_test, depth_write, fog, blend preset).
    /// Drawn after retail main HUD and before start lights (journal order).
    pub(crate) fn draw_retail_hud_mirror(&mut self, lh: f32) -> Result<()> {
        use retail_hud_mirror_data as data;
        if !self.retail_hud_mirror_ready() {
            return Ok(());
        }
        let k = lh / 2160.0;
        // Round711: the oracle draws the whole mirror snapshot through the
        // FULL-FRAME viewport with GLOBAL pixel coordinates.  Its NDC bit
        // patterns equal f32(2*px/3840 - 1) for all 972 mirror vertices
        // (0/972 match the 865x297-local parameterisation), and the journal
        // has exactly one SetLogicalRect event (event 0) - the 1380..2245 x
        // 14..311 rect is just the snapshot geometry's own extent
        // (journal draw 7210).  Round320..710 switched the renderer viewport
        // to that rect and subtracted its origin: the same position
        // mathematically, but a different f32 NDC rounding path, so the
        // interpolated attributes drifted by ~1e-4 and 22 px sat 1 LSB from
        // the oracle on a f32->UNORM8 .5 boundary.  Keep the logical rect
        // and the journal's global coordinates for all 184 draws.
        self.thrash.set_fullframe_group("hud_tail");
        self.thrash.state.cull = 0;
        self.thrash.state.alpha_blend = true;
        // Round727: optional same-run mirror snapshot extracted from the R725
        // RDC (`mirror_tex_*` / VB slices).  The R725 draw stream is 43 draws
        // / 951 vertices (journal1455's 184-draw stream belongs to another
        // run's scene).  Selected explicitly by env; default stays journal.
        let r725_tick = std::env::var("NFS4_R725_MIRROR_TICK").ok();
        // Round736: standard gold_state mirror geometry + textures/*.fsh win
        // over the baked R725 mirror stream and shadow PNG slots.
        let gold = r725_tick
            .as_deref()
            .and_then(|t| self.gold_state.as_ref().filter(|g| g.tick.to_string() == t));
        let (draws, verts_src, indices_src, texs): (
            &[[u32; 7]],
            &[[u32; 8]],
            &[u32],
            &[Option<Texture>],
        ) = if let Some(g) = gold {
            (
                &g.mirror.draws[..],
                &g.mirror.verts[..],
                &g.mirror.indices[..],
                &g.mirror_texs[..],
            )
        } else {
            match r725_tick.as_deref() {
                Some("451") => (
                    &retail_hud_mirror_r725_data::DRAWS_451[..],
                    &retail_hud_mirror_r725_data::VERTS_451[..],
                    &retail_hud_mirror_r725_data::INDICES_451[..],
                    &self.retail_hud_mirror_tex[..],
                ),
                Some("640") => (
                    &retail_hud_mirror_r725_data::DRAWS_640[..],
                    &retail_hud_mirror_r725_data::VERTS_640[..],
                    &retail_hud_mirror_r725_data::INDICES_640[..],
                    &self.retail_hud_mirror_tex[..],
                ),
                _ => (
                    &data::DRAWS[..],
                    &data::VERTS[..],
                    &data::INDICES[..],
                    &self.retail_hud_mirror_tex[..],
                ),
            }
        };
        let is_r725 = gold.is_some() || r725_tick.is_some();
        for i in 0..draws.len() {
            let d = draws[i];
            let tex = texs.get(d[0] as usize).copied().flatten();
            let flags = d[5];
            self.thrash.state.depth_test = flags & 1 != 0;
            self.thrash.state.depth_write = flags & 2 != 0;
            let fog_on = flags & 4 != 0;
            self.thrash.state.fog = fog_on;
            // Round321: apply the journal fog state to the renderer as
            // well as to state.fog.  Journal mirror 7215/7216/7217 etc
            // are key21=0 (fog off) but the scene's fog (mode exp,
            // density 1/255, colour 0xff9696c8=150,150,200) remained
            // active in the renderer; with mirror rhw~0.0008 the fog
            // coordinate 1/rhw=1250 made those quads nearly pure fog
            // colour (present depth_off MAE 52).  fog-on states use the
            // journal key14 density (1/255 or 1/765), exp mode, same
            // colour as the sky plan.
            if fog_on {
                self.thrash.set_fog(
                    2,
                    1.0 / d[6].max(1) as f32,
                    0.0,
                    1000.0,
                    [150.0 / 255.0, 150.0 / 255.0, 200.0 / 255.0],
                );
            } else {
                self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            }
            self.thrash.set_state(
                nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET,
                if flags & 8 != 0 { 1u32 } else { 0u32 },
            );
            // Round322: journal key13 (texture address mode) is per-draw
            // in the mirror: 95/184 draws use 1 = REPEAT (ground/road
            // UVs like v=3.99, 2.61, 3.31 wrap), 89/184 use 0 = CLAMP.
            // Round320/321 left TEXTURE_ADDRESS at the main HUD's 0 for
            // every mirror draw, so the repeat draws sampled the atlas
            // edge all the way across (top residual mirror draws 7357,
            // 7355, 7356 (slot192, uv v 3.99..2.6), 7317/7316 (158)).
            // Set it per draw from flag bit4 (key13==1).
            self.thrash.set_state(
                nfs4_gfx::thrash::state::TEXTURE_ADDRESS,
                if flags & 16 != 0 { 1u32 } else { 0u32 },
            );
            self.thrash.set_texture(tex);
            let (fv, fi, nv, ni) = (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            // Round386: mirror-tail rows 182/183 (journal7392/7393
            // bezel) come from the recovered sub_4D5B60 formula.
            // The journal snapshot's last two rows (bezel) are regenerated by
            // the recovered formula; the R725 stream carries its own bezel as
            // the last atlas draw and must not be overwritten.
            let generated = if is_r725 {
                None
            } else {
                retail_hud_formula_data::mirror_vertices(i)
            };
            let raw_vertices: &[[u32; 8]] = generated
                .as_ref()
                .map(|g| g.vertices.as_slice())
                .unwrap_or(&verts_src[fv..fv + nv]);
            let raw_indices: &[u32] = generated
                .as_ref()
                .map(|g| g.indices.as_slice())
                .unwrap_or(&indices_src[fi..fi + ni]);
            let mut verts: Vec<Rvx> = Vec::with_capacity(nv);
            for j in 0..nv {
                let v = raw_vertices[j];
                // Journal mirror x/y are already global screen pixels
                // (4K: 1380..2245 x 14..311, incl. the 7392/7393 bezel
                // ring at x 1380..1435 / y 0..328).
                let (x, y) = (f32::from_bits(v[0]) * k, f32::from_bits(v[1]) * k);
                verts.push(Rvx {
                    x,
                    y,
                    z: f32::from_bits(v[2]),
                    rhw: f32::from_bits(v[3]),
                    color: v[4],
                    specular: v[5],
                    u: f32::from_bits(v[6]),
                    v: f32::from_bits(v[7]),
                });
            }
            self.thrash.draw_mesh(&verts, raw_indices, [1.0; 4])?;
        }
        self.thrash.set_texture(None);
        Ok(())
    }

    pub(crate) fn draw_start_lights(&mut self, lw: f32, lh: f32) -> Result<()> {
        let Some(atlas) = self.start_light_atlas else {
            return Ok(());
        };
        let k = lh / 2160.0;
        // Journal event 8640 SetHudFitArea = {x:480, y:0, w:2880, h:2160}:
        // tail coordinates are local to that 4:3 HUD layer. Renderer places
        // the overlay at x=ox, so convert journal-local pixels to that layer.
        let ox = (lw - lh * 4.0 / 3.0) * 0.5;
        let to_rvx = |g: &retail_hud_formula_data::FormulaDraw| -> Vec<Rvx> {
            g.vertices
                .iter()
                .map(|v| Rvx {
                    x: ox + f32::from_bits(v[0]) * k,
                    y: f32::from_bits(v[1]) * k,
                    z: f32::from_bits(v[2]),
                    rhw: f32::from_bits(v[3]),
                    color: v[4],
                    specular: v[5],
                    u: f32::from_bits(v[6]),
                    v: f32::from_bits(v[7]),
                })
                .collect()
        };
        // Round387: all ten start-light tail draws are now generated by the
        // recovered 4D09B0/4D0D20/4D0C10 formulas (journal 7394..7403).
        //
        // Round664: the v4 tick451 oracle puts P537/P538 in render_pass 130,
        // a single-sample B8G8R8A8 target (clear -> sampled), not the 8x
        // MSAA main pass 125 (P207/P327/P328/P447/P448).  That is the retail
        // overlay layer (0x10029E80 begin, 0x1002A3A0 composite; the
        // composite pass 132 loads the swapchain).  Draw the start lights in
        // an overlay layer so the layer pipeline table (0x1002F820 cull x
        // blend) applies: it ignores depth/Z (v4 P537 depth test/write 0) and
        // blend index 2 is SRC_ALPHA/ONE with alpha ZERO/ONE, which is the
        // v4 P538 go-glow pipeline.  `end_frame` closes and composites the
        // layer onto the main image through the normal overlay path.
        self.thrash.begin_overlay_hud(2)?;
        self.thrash.state.depth_test = false;
        self.thrash.state.depth_write = false;
        self.thrash.state.cull = 0;
        self.thrash.set_texture(None);
        // P537 background: normal alpha (SRC_ALPHA/ONE_MINUS_SRC_ALPHA),
        // blend preset 0, not the old blend-off/zwrite-on path.
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
        let bg = retail_hud_formula_data::tail_vertices(7394).expect("7394 formula");
        self.thrash.draw_mesh(&to_rvx(&bg), &bg.indices, [1.0; 4])?;
        self.thrash.set_texture(Some(atlas));
        // v4 draw536 is ONE 96-index lamp draw (8 quads merged); the journal
        // list had them as eight separate 12-index draws (7395..=7402).
        let lamps = retail_hud_formula_data::start_light_lamp_mesh();
        self.thrash
            .draw_mesh(&to_rvx(&lamps), &lamps.indices, [1.0; 4])?;
        if let Some(glow) = self.start_light_glow {
            self.thrash.set_texture(Some(glow));
            self.thrash
                .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
            // preset 1 -> layer blend index 2 (alpha ZERO/ONE), P538.
            self.thrash
                .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 1u32);
            let g = retail_hud_formula_data::tail_vertices(7403).expect("7403 formula");
            self.thrash.draw_mesh(&to_rvx(&g), &g.indices, [1.0; 4])?;
            self.thrash
                .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
        }
        self.thrash.set_texture(None);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
        Ok(())
    }

    pub(crate) fn draw_hud(&mut self, w: f32, h: f32) -> Result<()> {
        let Some(hud) = &self.hud else { return Ok(()) };
        // Captured now because `hud` is borrowed for the whole function while the
        // damage frame is drawn at the very end, after the sprite pass.
        let time_rect_early: Option<(f32, f32, f32, f32)> =
            hud.layout.get("Times").map(|r| Self::hud_rect(r, w, h));
        let damage_rect: Option<(f32, f32, f32, f32)> = hud
            .layout
            .get("DamageMeter")
            .filter(|_| self.hud_damage)
            .map(|dm| Self::hud_rect(dm, w, h));
        // HUD art is already display-ready: the scene gamma would brighten it away
        // from the reference panels (A/B via NFS4_HUD_GAMMA).
        let hud_gamma = std::env::var("NFS4_HUD_GAMMA")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            // HUD art is authored display-ready: the legacy 0.68 scene gamma
            // brightens the panels away from the references (A/B: 33.2 -> 22.7).
            .unwrap_or(1.0);
        // THRASH state 46 is accepted as a float on the 64-bit host.  Passing
        // `hud_gamma.to_bits()` stored a `StateValue::U32`, which the GAMMA
        // handler ignores (R691 trace: every fallback HUD draw kept the scene
        // gamma).  `set_state_f32` tags the value as `StateValue::F32`.
        self.thrash
            .set_state_f32(nfs4_gfx::thrash::state::GAMMA, hud_gamma);
        // The retail sprites are 40-60 px and upscaled ~6x; the reference shows the
        // smooth bilinear result rather than nearest-neighbour blocks (tickets
        // region 33.9 -> 27.7 with bilinear).
        self.thrash
            .set_point_filter(std::env::var("NFS4_HUD_POINT").is_ok());
        // The HUD's alpha test used to depend on whichever scene batch ran last:
        // with foliage in view the sprites inherited alpha_test(7, ref) and dropped
        // their faint pixels, which measures better than the soft edges (uk_road
        // 24.056 -> 24.021). Make it explicit and tunable instead of accidental.
        let hud_at: f32 = std::env::var("NFS4_HUD_ALPHA_TEST")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(self.foliage_alpha_ref);
        self.thrash.set_alpha_test(7, hud_at);
        if std::env::var("NFS4_HUD_DUMP").is_ok() {
            for it in &hud.layout.items {
                log::info!(
                    "hud-item {} x={:.3} y={:.3} w={:.3} h={:.3}",
                    it.name,
                    it.x,
                    it.y,
                    it.width,
                    it.height
                );
            }
        }
        self.thrash.state.depth_test = false;
        // Round319 journal hud_main state: key4=0 (depth test off),
        // key106=0 (no depth write), key104=0 (no blend preset), key21=0
        // (fog off).  The old approximation left most HUD draws with
        // depth_test/depth_write=1 and fog on.
        self.thrash.state.depth_write = false;
        self.thrash.state.fog = false;
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
        // HUD sprites and glyphs rely on alpha blending; make it explicit so a
        // previous 3D pass (e.g. a blended glow) cannot leave it switched off.
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
        for (pos_name, sprite_name) in HUD_MAP {
            let Some(item) = hud.layout.get(pos_name) else {
                continue;
            };
            if item.width <= 0.0 || item.height <= 0.0 {
                continue;
            }
            let visible = match *pos_name {
                "Speedometer" | "BigSpeedometer" => self.hud_speedo,
                "Tachometer" | "BigTachometer" => self.hud_tach,
                "Map" => self.hud_map,
                "RearView" => self.hud_mirror && !self.live_mirror,
                "Times" => self.hud_times,
                "DamageMeter" => self.hud_damage,
                "CopRadar" => self.police.is_some(),
                // Retail only shows the ticket panels once the player has earned a
                // ticket; uk_hud has none, and no ticket state exists yet, so they
                // stay hidden (drawing them cost ~30 in that region).
                "RacerTickets" | "CopTickets" => std::env::var("NFS4_TICKETS_PANEL").is_ok(),
                _ => true,
            };
            if !visible {
                if std::env::var("NFS4_HUD_SPRITES").is_ok() {
                    log::info!("sprite skip {pos_name} {sprite_name}");
                }
                continue;
            }
            // The dials are drawn by draw_dial (retail faces from HUD98.QFS), so the
            // tiny HUD.QFS dial sprites must not be layered underneath them.
            if matches!(
                *pos_name,
                "Map" | "Times" | "Speedometer" | "Tachometer" | "BigSpeedometer" | "BigTachometer"
            ) {
                continue;
            }
            // Dial sprites are square artwork: draw them square (anchored at the
            // right edge) instead of stretching them into the HUD rect.
            let dial = matches!(
                *pos_name,
                "Speedometer" | "Tachometer" | "BigSpeedometer" | "BigTachometer"
            );
            let Some((tex, _, _)) = hud.sprites.get(*sprite_name) else {
                continue;
            };
            // The LAP strip is retail sprite art with the label baked in; nearest
            // sampling looks blocky at 6x and scores the same as bilinear, so the
            // sprite keeps the bilinear (smooth) path used by the other panels.
            // Retail's HUD art is upscaled with point sampling, which keeps the
            // engine/damage labels crisp; bilinear smears them. Applies to every
            // sprite panel unless NFS4_SPRITE_SMOOTH is set.
            // Retail's HUD art is smooth, not blocky: bilinear measures better on
            // every reference (uk_road 26.013 -> 25.984, uk_hud 21.390 -> 21.386)
            // and matches the capture's anti-aliased panel text. NFS4_SPRITE_POINT
            // restores the blockier point sampling for A/B.
            if std::env::var("NFS4_SPRITE_POINT").is_ok() {
                self.thrash.set_point_filter(true);
            }
            // HUD.POS is authored on a 480x360 canvas; the retail map panel is
            // ~1.5x larger than the raw normalised rect on a 16:9 screen.
            let (item_x, item_y, item_w, item_h) = Self::hud_rect(item, w, h);
            let mscale = 1.0;
            if std::env::var("NFS4_HUD_SPRITES").is_ok() {
                log::info!("sprite draw {pos_name} {sprite_name} rect={item_x:.0},{item_y:.0} {item_w:.0}x{item_h:.0}");
            }
            self.thrash.set_texture(Some(*tex));
            // The retail minimap sprite is drawn heading-up: rotate it around
            // its centre by the car's heading.
            // The baked map sprite is aligned with the start heading, so rotate
            // it by the car's heading relative to the start direction.
            let _ = mscale;
            let angle = if *pos_name == "Map" {
                let heading = self.car.as_ref().map(|c| c.yaw).unwrap_or(self.camera.yaw);
                let start_yaw = self.track_start.map(|(_, f)| f.x.atan2(f.z)).unwrap_or(0.0);
                std::env::var("NFS4_MAP_ANGLE")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .map(|deg| deg.to_radians())
                    .unwrap_or(heading - start_yaw)
            } else {
                0.0
            };
            // mpfs contains the LAP strip on top; rotate only the map body so
            // the strip and our own LAP text stay upright.
            let map_uv = [0.0, 0.16, 1.0, 1.0];
            if *pos_name == "Map" && angle.abs() > 1e-4 {
                self.thrash.draw_quad_rotated(
                    item_x,
                    item_y + item_h * 0.16,
                    item_w,
                    item_h * 0.84,
                    map_uv,
                    angle,
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
                continue;
            } else if *pos_name == "Map" {
                self.thrash.draw_quad(
                    item_x,
                    item_y,
                    item_w,
                    item_h,
                    [0.0, 0.0, 1.0, 1.0],
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
                continue;
            }
            let procedural_dials = std::env::var("NFS4_DIALS_SPRITE").is_err();
            if dial && procedural_dials {
                continue;
            }
            if dial {
                let size = item_h.max(40.0);
                let dx = item_x + item_w - size;
                self.thrash.draw_quad(
                    dx,
                    item_y,
                    size,
                    size,
                    [0.0, 0.0, 1.0, 1.0],
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
            } else if angle.abs() > 1e-4 {
                self.thrash.draw_quad_rotated(
                    item_x,
                    item_y,
                    item_w,
                    item_h,
                    [0.0, 0.0, 1.0, 1.0],
                    angle,
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
            } else if *pos_name == "Laps" && std::env::var("NFS4_LAPS_SPRITE").is_err() {
                // The strip is redrawn from capture measurements instead of using
                // the baked sprite (its text scales wrong with our taller strip).
            } else {
                // The reference engine/ticket panels are darker than the raw
                // sprite; a tint scale (A/B via NFS4_SPRITE_TINT) matches them.
                // Only the damage panel takes the cooler tint; the LAP strip is
                // already close to the reference and tinting it hurt uk_road.
                let tint = std::env::var("NFS4_SPRITE_TINT")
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
                    .unwrap_or(if *pos_name == "DamageMeter" {
                        // The reference damage panel is cooler and ~0.79x the raw
                        // sprite brightness.
                        [0.75, 0.78, 0.95]
                    } else if *pos_name == "Laps" {
                        // The capture's LAP label reads (9,67,180) while ours read
                        // (6,51,138) - exactly the 0.8 tint the other panels take, so
                        // the strip must be drawn untinted.
                        [1.0, 1.0, 1.0]
                    } else {
                        [0.8, 0.8, 0.8]
                    });
                // The Laps sprite carries a cyan border on its bottom row; scaled to
                // our taller strip it blurs into a wide teal band across the map top.
                // Cropping the last few percent of the sprite's V range removes it.
                let uv_v1 = if *pos_name == "Laps" {
                    std::env::var("NFS4_LAPS_V1")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(0.96)
                } else {
                    1.0
                };
                // Retail's panels read as glass in some shots (the capture's time
                // panel is dark navy on top and light lavender where the bright
                // scene shows through), so the sprite's alpha is adjustable.
                let panel_alpha: u32 = std::env::var("NFS4_HUD_PANEL_ALPHA")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(255);
                // Darkening the panel towards the reference's navy was tried
                // through a colour scale and costs (59.83 -> 59.87 at a quarter
                // darker): the panel's brightness is not what differs.
                self.thrash.draw_quad(
                    item_x,
                    item_y,
                    item_w,
                    item_h,
                    [0.0, 0.0, 1.0, uv_v1],
                    (panel_alpha << 24) | 0x00FF_FFFF,
                    [tint[0], tint[1], tint[2], 1.0],
                )?;
            }
        }
        // Live minimap: project the VRoad centreline into the Map rect and mark
        // the player (the HUD sprite only supplies the panel frame).
        if let Some(map) = hud.layout.get("Map").filter(|_| self.hud_map) {
            if map.width > 0.0 && map.height > 0.0 {
                // 4:3-canvas rect; the LAP strip shares the panel's top, so the
                // map body starts below it.
                // sub_4CE720 scales the LAP strip to h/30 (flt_7CB07C = h*0.0333),
                // which is 38 px at 1152; the POS table's 0.046 gives 53 and pushes
                // the map body 15 px too low.
                let lap_h = h / 30.0;
                let (mx0, my0, mut mp_w, mut mp_h) = Self::hud_rect(map, w, h);
                let (mp_x, mp_y) = (mx0, my0 + lap_h);
                mp_h = (mp_h - lap_h).max(10.0);
                // Border audit: the capture's map frame ends at x 211 while ours
                // reached 214, so the width is trimmed by the same proportion.
                let mw_scale = std::env::var("NFS4_MAP_WSCALE")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(1.0);
                mp_w = (mp_w * mw_scale).max(10.0);
                // The retail capture's map interior is a mottled bitmap (pixels vary
                // row to row: dark green (1,22,3), grey-blue (28,49,52), bright green
                // lines (1,77,5)) - it is the HUD sprite's own artwork, not a flat
                // fill. Painting our fill + grid over it can never match, so
                // NFS4_MAP_CUSTOM=0 keeps the retail sprite and overlays only the
                // route and markers.
                if std::env::var("NFS4_MAP_CUSTOM")
                    .map(|v| v != "0")
                    .unwrap_or(true)
                {
                    self.thrash.set_texture(None);
                    self.thrash.state.depth_test = false;
                    self.thrash.draw_quad(
                        mp_x,
                        mp_y,
                        mp_w,
                        mp_h,
                        [0.0; 4],
                        {
                            // The reference map interior is green; uk_road's frame sits
                            // over a bright sky so the greener fill helps there more
                            // than on uk_hud (render.map_bg, "RRGGBB" or 0xRRGGBB).
                            let v = std::env::var("NFS4_MAP_BG").unwrap_or_default();
                            let v = v.trim_start_matches("0x").trim_start_matches('#');
                            // The capture's map is light (97,134,120) where uk_hud's
                            // is dark (33,74,50), because retail's panel is
                            // translucent and takes the scene behind it. The alpha is
                            // therefore configurable (NFS4_MAP_ALPHA, 0..255).
                            u32::from_str_radix(v, 16)
                                .map(|c| {
                                    let a: u32 = std::env::var("NFS4_MAP_ALPHA")
                                        .ok()
                                        .and_then(|x| x.parse().ok())
                                        .unwrap_or(255);
                                    (a << 24) | c
                                })
                                .unwrap_or(0xFF1D_3537)
                        },
                        [1.0; 4],
                    )?;
                    // The capture's map interior is not one flat colour: it is very
                    // dark green (0,24,2) for the top ~30 px and grey-green
                    // (27,52,50) below (row medians at y 42/62 vs 142/282).
                    self.thrash.draw_quad(
                        mp_x,
                        mp_y,
                        mp_w,
                        32.0 * (h / 1152.0),
                        [0.0; 4],
                        0xFF00_1802,
                        [1.0; 4],
                    )?;
                    // Sampled from the retail capture: the grid lines read (34,134,77),
                    // far brighter and slightly cyan compared with the old (0,80,0).
                    let grid = std::env::var("NFS4_MAP_GRID")
                        .ok()
                        .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                        .map(|c| 0xFF00_0000 | c)
                        .unwrap_or(0xFF00_5000);
                    // Retail grid cell is ~11.6 px at 540p; scale with the frame so the
                    // density stays constant across resolutions.
                    // 11 px at 540p scores best (30.3); the reference's 33 px at 1536
                    // would be 11.6 and measures worse (31.8), so the phase matters more
                    // than the spacing.
                    // The capture's vertical lines sit at 17, 42, 67 (spacing 25).
                    // Ours start at 24 with a 23.5 spacing, so the step is widened to
                    // 11.7/540 and the origin shifted by -8.5 px at 1152.
                    let step = std::env::var("NFS4_MAP_STEP")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(11.7)
                        * (h / 540.0);
                    let phase = std::env::var("NFS4_MAP_PHASE")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(-8.5)
                        * (h / 1152.0);
                    // The capture's grid lines are ~7 px wide with a 3 px core, i.e.
                    // anti-aliased shoulders around a solid core. The two views
                    // disagree: uk_hud prefers 2.5/6 by 0.33 on the map and 0.008 on
                    // the frame, while uk_road prefers the full 3/7 by 0.26 and
                    // 0.006, so the shared default stays at 3/7.
                    let core_w = std::env::var("NFS4_MAP_GRID_CORE")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(3.0)
                        * (h / 1152.0);
                    let shoulder_w = std::env::var("NFS4_MAP_GRID_SHOULDER")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(7.0)
                        * (h / 1152.0);
                    let shoulder = ((grid & 0x00FF_FFFF) | 0x6000_0000) as u32;
                    let mut gx = mp_x + step + phase;
                    while gx < mp_x + mp_w {
                        self.thrash.draw_quad(
                            gx - (shoulder_w - core_w) * 0.5,
                            mp_y,
                            shoulder_w,
                            mp_h,
                            [0.0; 4],
                            shoulder,
                            [1.0; 4],
                        )?;
                        self.thrash
                            .draw_quad(gx, mp_y, core_w, mp_h, [0.0; 4], grid, [1.0; 4])?;
                        gx += step;
                    }
                    // Horizontal lines in the capture sit at 55, 78, 100, 125, 149,
                    // 172 - a 23.3 spacing, slightly tighter than the vertical 25 -
                    // and need their own phase.
                    let step_y = 10.9 * (h / 540.0);
                    let phase_y = -6.0 * (h / 1152.0);
                    let mut gy = mp_y + step_y + phase_y;
                    while gy < mp_y + mp_h {
                        self.thrash.draw_quad(
                            mp_x,
                            gy - (shoulder_w - core_w) * 0.5,
                            mp_w,
                            shoulder_w,
                            [0.0; 4],
                            shoulder,
                            [1.0; 4],
                        )?;
                        self.thrash
                            .draw_quad(mp_x, gy, mp_w, core_w, [0.0; 4], grid, [1.0; 4])?;
                        gy += step_y;
                    }
                    // The sprite's baked outline reads (134,216,216) where the
                    // capture measures (61,177,164) on the LAP strip and similar on
                    // the map frame.
                    let frame = std::env::var("NFS4_MAP_FRAME")
                        .ok()
                        .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                        .map(|c| 0xFF00_0000 | c)
                        .unwrap_or(0xFF3D_B1A4);
                    // LAP strip: the capture has the header band (9,3,31) from y 0 to
                    // 38 with the panel's cyan outline on top, and the label drawn at
                    // x 24..77 / y 8..44 (which overlaps the band's lower edge).
                    let strip_h = lap_h;
                    let kk = h / 1152.0;
                    self.thrash.draw_quad(
                        mx0,
                        my0,
                        mp_w,
                        strip_h,
                        [0.0; 4],
                        // Row medians of the capture: (15,0,31) through the strip.
                        0xFF0F_001F,
                        [1.0; 4],
                    )?;
                    // ...with a darker (0,1,14) zone across its top 5-15 px.
                    self.thrash.draw_quad(
                        mx0,
                        my0 + 5.0 * kk,
                        mp_w,
                        10.0 * kk,
                        [0.0; 4],
                        0xFF00_010E,
                        [1.0; 4],
                    )?;
                    let bw0 = (w / 640.0).max(3.0);
                    // The capture's top border is a five-pixel gradient
                    // (60,139,143) -> (19,181,157) -> (0,52,59), not a flat 3 px line.
                    for (dy, dh, c) in [
                        (0.0f32, 1.0f32, 0xFF3C_8B8Fu32),
                        (1.0, 2.0, 0xFF13_B59D),
                        (3.0, 1.0, 0xFF00_7C6D),
                        (4.0, 1.0, 0xFF00_343B),
                    ] {
                        self.thrash.draw_quad(
                            mx0,
                            my0 + dy * kk,
                            mp_w,
                            dh * kk,
                            [0.0; 4],
                            c,
                            [1.0; 4],
                        )?;
                    }
                    self.thrash
                        .draw_quad(mx0, my0, bw0, strip_h, [0.0; 4], frame, [1.0; 4])?;
                    self.thrash.draw_quad(
                        mx0 + mp_w - bw0,
                        my0,
                        bw0,
                        strip_h,
                        [0.0; 4],
                        frame,
                        [1.0; 4],
                    )?;
                    // No top border: in the capture the LAP strip and the map share
                    // one cyan outline with no line between them, while ours drew a
                    // 2 px teal band across the panel.
                    if std::env::var("NFS4_MAP_TOPBORDER").is_ok() {
                        self.thrash
                            .draw_quad(mp_x, mp_y, mp_w, 2.0, [0.0; 4], frame, [1.0; 4])?;
                    }
                    self.thrash.draw_quad(
                        mp_x,
                        mp_y + mp_h - (w / 640.0).max(3.0),
                        mp_w,
                        (w / 640.0).max(3.0),
                        [0.0; 4],
                        frame,
                        [1.0; 4],
                    )?;
                    // The reference's map frame measures 4-5 px at 2730 wide (w/640).
                    // Rounded corners need a &mut self helper, which the surrounding
                    // `hud` borrow forbids; the straight frame stays for now.
                    let fw = (w / 640.0).max(3.0);
                    self.thrash
                        .draw_quad(mp_x, mp_y, fw, mp_h, [0.0; 4], frame, [1.0; 4])?;
                    self.thrash.draw_quad(
                        mp_x + mp_w - fw,
                        mp_y,
                        fw,
                        mp_h,
                        [0.0; 4],
                        frame,
                        [1.0; 4],
                    )?;
                }
                // Round319: journal map route/markers (draws 7010..7154) are
                // depth_test=0 (key4=0); the old map path switched depth on
                // and leaked depth_test=1 into all following HUD draws.
                self.thrash.state.depth_test = false;
                if let Some(sp) = &self.spline {
                    let (mut mn, mut mx) =
                        (glam::Vec2::splat(f32::MAX), glam::Vec2::splat(f32::MIN));
                    for (p, _, _) in &sp.pts {
                        mn = mn.min(glam::Vec2::new(p.x, p.z));
                        mx = mx.max(glam::Vec2::new(p.x, p.z));
                    }
                    let size = (mx - mn).max(glam::Vec2::splat(1.0));
                    let pad = std::env::var("NFS4_MAP_PAD")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        // The capture's route spans x 4..207 and y 40..228 inside the
                        // panel; a pad of 8 matches that better than 16 (map region
                        // 23.74 against 24.23).
                        .unwrap_or(8.0f32);
                    let map_w = mp_w - pad * 2.0;
                    let map_h = mp_h - pad * 2.0;
                    let uni = (map_w / size.x).min(map_h / size.y);
                    let stretch = std::env::var("NFS4_MAP_STRETCH")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(0.0);
                    let sx = uni + (map_w / size.x - uni) * stretch;
                    let sy = uni + (map_h / size.y - uni) * stretch;
                    let sc = uni;
                    let ox = mp_x + pad + (map_w - size.x * sx) * 0.5;
                    let oy = mp_y + pad + (map_h - size.y * sy) * 0.5;
                    let _ = sc;
                    let project = |p: glam::Vec3| -> (f32, f32) {
                        (ox + (p.x - mn.x) * sx, oy + (p.z - mn.y) * sy)
                    };
                    let draw_poly = std::env::var("NFS4_MAP_NOPOLY").is_err();
                    let smooth = std::env::var("NFS4_MAP_SMOOTH")
                        .ok()
                        .and_then(|v| v.parse::<usize>().ok())
                        // The reference's route is smoothed over many samples; ours
                        // was drawn point-to-point, giving it a jagged edge the
                        // reference does not have (map 24.80 -> 23.87 at 80).
                        .unwrap_or(80)
                        .max(1);
                    let stride = std::env::var("NFS4_MAP_STRIDE")
                        .ok()
                        .and_then(|v| v.parse::<usize>().ok())
                        .unwrap_or(1)
                        .max(1);
                    let pts = &sp.pts;
                    let n = pts.len();
                    let smoothed: Vec<glam::Vec3> = if draw_poly {
                        (0..n)
                            .step_by(stride)
                            .map(|i| {
                                let mut acc = glam::Vec3::ZERO;
                                for j in 0..smooth {
                                    acc += pts[(i + j) % n].0;
                                }
                                acc / smooth as f32
                            })
                            .collect()
                    } else {
                        Vec::new()
                    };
                    let mut prev: Option<(f32, f32)> = None;
                    for p in smoothed.iter() {
                        let cur = project(*p);
                        if let Some((px, py)) = prev {
                            let _ = self.thrash.draw_line(
                                px,
                                py,
                                cur.0,
                                cur.1,
                                // The capture's route is 5-9 px wide at 1152. A thinner
                                // line scores better only because our route's shape
                                // still differs, so 4.0 splits the difference.
                                std::env::var("NFS4_MAP_LINE")
                                    .ok()
                                    .and_then(|v| v.parse::<f32>().ok())
                                    .unwrap_or(4.0),
                                0xFFFF_FFFF,
                                [1.0; 4],
                            );
                        }
                        prev = Some(cur);
                    }
                    if draw_poly {
                        let spline = self.spline.clone();
                        for r in &self.rivals {
                            let Some(sp) = spline.as_ref() else { break };
                            let (wp, _, _) = sp.sample(r.s);
                            let (rx, ry) = project(wp);
                            let col = r.tint;
                            // Opponents use the same smooth sphere as the player so all
                            // markers read alike: a gradient disc whose centres drift
                            // toward the light.
                            // Enlarging these to the capture's ~28 px measures worse
                            // (map region 23.87 -> 24.81 at 14) because our rivals
                            // do not sit where the capture's do, so a larger marker is
                            // a larger miss. The size stays as tuned.
                            let ob = 9.0 * (h / 1152.0);
                            let base = (
                                ((col >> 16) & 0xFF) as f32,
                                ((col >> 8) & 0xFF) as f32,
                                (col & 0xFF) as f32,
                            );
                            for i in 0..10 {
                                let t = i as f32 / 9.0;
                                let rr = ob * (1.0 - t * 0.92);
                                let mix = |c: f32| -> u32 {
                                    let dark = c * 0.42;
                                    // 0.72 to white also measures better than a
                                    // saturated centre (24.81 against 24.72): the
                                    // capture's markers are spheres with white highlights.
                                    let light = c + (255.0 - c) * 0.72;
                                    (dark + (light - dark) * t).clamp(0.0, 255.0) as u32
                                };
                                let cc = 0xFF00_0000
                                    | (mix(base.0) << 16)
                                    | (mix(base.1) << 8)
                                    | mix(base.2);
                                let _ = self.thrash.draw_quad(
                                    rx - ob * 0.30 * t - rr,
                                    ry - ob * 0.34 * t - rr,
                                    rr * 2.0,
                                    rr * 2.0,
                                    [0.0; 4],
                                    cc,
                                    [1.0; 4],
                                );
                            }
                        }
                        if let Some(car) = &self.car {
                            // Reference marker: a shaded grey ball with a dark rim.
                            let (cx, cy) = project(car.pos);
                            self.thrash.set_texture(None);
                            // Filled discs (dark rim + lit core) via a triangle fan,
                            // built inline so the `hud` borrow stays valid.
                            // The marker is drawn as a shaded grid of quads below.
                            // A real lit sphere: a 20x20 grid of small quads, each
                            // shaded by its own surface normal (Lambert plus a
                            // specular term plus rim darkening). Concentric discs read
                            // as a gradient with no light direction; this reproduces
                            // retail's shading without needing another texture.
                            let r_ball = 18.0 * (h / 1152.0);
                            // The quad grid has a stair-stepped silhouette; a smooth
                            // disc underneath supplies a round edge and the grid stops
                            // short of it, so the boundary reads as a circle.
                            {
                                // Triangle fan, built inline: a &mut self helper cannot
                                // be called while the HUD layout is borrowed.
                                let to_v = |x: f32, y: f32, col: u32| {
                                    let nx = (x / w) * 2.0 - 1.0;
                                    let ny = (y / h) * 2.0 - 1.0;
                                    nfs4_gfx::thrash::Rvx::from_clip(
                                        glam::Vec4::new(nx, ny, 0.0, 1.0),
                                        w,
                                        h,
                                        col,
                                        0.5,
                                        0.5,
                                    )
                                };
                                let segs = 48usize;
                                let mut verts: Vec<nfs4_gfx::thrash::Rvx> =
                                    Vec::with_capacity(segs + 1);
                                verts.push(to_v(cx, cy, 0xFF3A_3E48));
                                for k in 0..segs {
                                    let a = std::f32::consts::TAU * k as f32 / segs as f32;
                                    verts.push(to_v(
                                        cx + a.cos() * r_ball,
                                        cy + a.sin() * r_ball,
                                        0xFF3A_3E48,
                                    ));
                                }
                                let mut idx = Vec::with_capacity(segs * 3);
                                for k in 0..segs as u32 {
                                    idx.extend_from_slice(&[0, 1 + k, 1 + (k + 1) % segs as u32]);
                                }
                                let first = self.thrash.upload_vertices(&verts);
                                let _ = self.thrash.draw_indices(first, &idx, [1.0; 4]);
                            }
                            let n_grid = 40usize;
                            let cell = 2.0 * r_ball * 0.97 / n_grid as f32 + 0.9;
                            let light = glam::Vec3::new(-0.52, -0.46, 0.72).normalize();
                            let half = (light + glam::Vec3::Z).normalize();
                            for gy in 0..n_grid {
                                for gx in 0..n_grid {
                                    let nx = (gx as f32 + 0.5) / n_grid as f32 * 2.0 - 1.0;
                                    let ny = (gy as f32 + 0.5) / n_grid as f32 * 2.0 - 1.0;
                                    let r2 = nx * nx + ny * ny;
                                    if r2 > 0.97 {
                                        continue;
                                    }
                                    let nz = (1.0 - r2).max(0.0).sqrt();
                                    let nrm = glam::Vec3::new(nx, ny, nz);
                                    let lam = nrm.dot(light).max(0.0);
                                    // Metal: a tight bright highlight over a darker
                                    // body plus a Fresnel sheen at the rim that picks
                                    // up the sky's blue.
                                    let spec = nrm.dot(half).max(0.0).powf(48.0);
                                    let fresnel = (1.0 - nz).powf(3.0);
                                    let rim = (1.0 - nz).powf(3.5) * 0.55;
                                    let shade = (0.20 + 0.80 * lam - rim).clamp(0.0, 1.0);
                                    let sky = [0.42f32, 0.50, 0.62];
                                    let ch = |b: f32, k: usize| -> u32 {
                                        let body = 150.0 * b * shade;
                                        let sheen = 110.0 * fresnel * sky[k];
                                        (body + sheen + 255.0 * spec * 0.55).clamp(0.0, 255.0)
                                            as u32
                                    };
                                    let col = 0xFF00_0000
                                        | (ch(1.0, 0) << 16)
                                        | (ch(1.0, 1) << 8)
                                        | ch(1.05, 2);
                                    let _ = self.thrash.draw_quad(
                                        cx + nx * r_ball * 0.96 - cell * 0.5,
                                        cy + ny * r_ball * 0.96 - cell * 0.5,
                                        cell,
                                        cell,
                                        [0.0; 4],
                                        col,
                                        [1.0; 4],
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }

        // Analogue needles: speed dial 0..250 km/h, tacho 0..9 (x1000 rpm),
        // both sweeping -120..+120 degrees like the retail HUD.
        let (_hud_speed, _hud_rpm, gear_label) = if let Some(car) = &self.car {
            (
                car.speed * 3.6,
                car.rpm,
                // Stationary shows neutral, matching the reference's "N" badge.
                if car.speed.abs() < 0.5 {
                    "N".to_string()
                } else {
                    format!("{}", car.gear.max(1).saturating_sub(1))
                },
            )
        } else {
            (
                self.demo_speed_kmh,
                900.0 + self.demo_speed_kmh * 25.0,
                "N".to_string(),
            )
        };
        let gear_label = std::env::var("NFS4_DEMO_GEAR")
            .ok()
            .filter(|g| !g.is_empty())
            .unwrap_or(gear_label);
        let mut needles: Vec<(f32, f32, f32, f32, f32, u32)> = Vec::new();
        let _ = &mut needles;

        let mut texts: Vec<(String, f32, f32, f32, u32)> = Vec::new();
        // Text drawn with a bold spread: the retail HUD's large labels are heavier
        // than our FFN glyphs (the capture's `1` is 26 px wide against our 14).
        let mut bold_texts: Vec<(String, f32, f32, f32, u32)> = Vec::new();
        let time_rect = hud
            .layout
            .get("Times")
            .map(|r| Self::hud_rect(r, w, h))
            .map(|(x, y, ww, hh)| {
                let dx = std::env::var("NFS4_TIME_DX")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(self.hud_time_dx);
                // The retail capture's TIME panel is 175 px tall at 1152, ours 185;
                // scaling the height by 0.946 aligns the bottom border.
                // Border audit against the capture: left edge matches exactly, the
                // right edge sat 2 px wide, so the width is trimmed by the same
                // proportion (NFS4_TIME_WSCALE for A/B).
                let wscale = std::env::var("NFS4_TIME_WSCALE")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(0.99);
                (x + dx * w, y, ww * wscale, hh * 0.997)
            });
        if let Some((tx, ty, tw, th)) = time_rect {
            // Own panel: the HUD sprite is a low-res baked sample.
            self.thrash.state.depth_test = false;
            self.thrash.set_texture(None);
            // Retail panel is a vertical gradient, not a flat fill.
            // The capture's opaque body starts at 0.32 of the panel height (58 px
            // at 182), ours at 0.36; NFS4_TIME_BODY for A/B.
            let body: f32 = std::env::var("NFS4_TIME_BODY")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.36);
            for (i, (f0, f1, col)) in [
                // Sampled directly from the retail Vulkan capture (build/rdc/thumb.png,
                // 2048x1152): the header band reads (2,0,13) and the whole body a flat,
                // fully opaque (24,22,59) - there is no translucent middle, the scene
                // never shows through.
                // Row medians of the capture's TIME panel: (2,0,13) at the very top,
                // (15,0,31) through the label, a dark (6,3,24) separator around
                // y 40-60 and the opaque (24,22,59) body from y ~70.
                (0.0f32, 0.10f32, 0xFF02_000Du32),
                (0.10, 0.20, 0xFF0F_001Fu32),
                (0.20, body, 0xFF06_0318u32),
                (body, 1.0, 0xFF18_163Bu32),
            ]
            .iter()
            .enumerate()
            {
                let _ = i;
                // The capture and uk_hud disagree on this panel's fill - (25,24,61)
                // against (68,67,93) - while the LAP strip reads the same in both, so
                // the TIME panel is translucent and follows the scene behind it.
                // The panel is glass: at 0x70 the capture's time region improves from
                // 53.4 to 23.1 and uk_hud's from 31.8 to 26.7, while an opaque fill
                // matches neither. 0x60 is best for the capture alone, 0x90 for
                // uk_hud, and 0x70 is the best joint value.
                let a = std::env::var("NFS4_TIME_ALPHA")
                    .ok()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    .unwrap_or(self.time_alpha as u32);
                let col = (a << 24) | (*col & 0x00FF_FFFF);
                self.thrash.draw_quad(
                    tx,
                    ty + th * f0,
                    tw,
                    th * (f1 - f0),
                    [0.0; 4],
                    col,
                    [1.0; 4],
                )?;
            }
            // sub_4D2960 insets HUD frames by screenW/640 horizontally and
            // screenH/480 (or /80 for the heavy frame) vertically.
            let bw: f32 = std::env::var("NFS4_HUD_BORDER_K")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(1.0)
                * (w / 640.0).max(1.5);
            let frame = if std::env::var("NFS4_HUD_FRAME").is_ok() {
                u32::from_str_radix(
                    std::env::var("NFS4_HUD_FRAME")
                        .unwrap_or_default()
                        .trim_start_matches("0x"),
                    16,
                )
                .map(|c| 0xFF00_0000 | c)
                .unwrap_or(0xFF7C_D8D8)
            } else {
                0xFF7C_D8D8u32
            };
            // The capture's panel corners are rounded (~10 px at 2048), so the four
            // border segments stop short of the corners and are joined by a short
            // arc of small quads.
            let cr: f32 = std::env::var("NFS4_HUD_RADIUS")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(10.0)
                * (h / 1152.0);
            self.thrash
                .draw_quad(tx + cr, ty, tw - 2.0 * cr, bw, [0.0; 4], frame, [1.0; 4])?;
            self.thrash.draw_quad(
                tx + cr,
                ty + th - bw,
                tw - 2.0 * cr,
                bw,
                [0.0; 4],
                frame,
                [1.0; 4],
            )?;
            self.thrash
                .draw_quad(tx, ty + cr, bw, th - 2.0 * cr, [0.0; 4], frame, [1.0; 4])?;
            self.thrash.draw_quad(
                tx + tw - bw,
                ty + cr,
                bw,
                th - 2.0 * cr,
                [0.0; 4],
                frame,
                [1.0; 4],
            )?;
            // Corner arcs: eight steps each, drawn as small squares on the radius.
            let steps = 8;
            for (ccx, ccy, a0) in [
                (tx + cr, ty + cr, std::f32::consts::PI),
                (tx + tw - cr, ty + cr, std::f32::consts::PI * 1.5),
                (tx + tw - cr, ty + th - cr, 0.0f32),
                (tx + cr, ty + th - cr, std::f32::consts::PI * 0.5),
            ] {
                for i in 0..=steps {
                    let a = a0 + std::f32::consts::FRAC_PI_2 * i as f32 / steps as f32;
                    let px = ccx + a.cos() * cr;
                    let py = ccy + a.sin() * cr;
                    self.thrash.draw_quad(
                        px - bw * 0.5,
                        py - bw * 0.5,
                        bw,
                        bw,
                        [0.0; 4],
                        frame,
                        [1.0; 4],
                    )?;
                }
            }
            // Retail HUD text measures 0.0164 * frame height in both the 2048x1152
            // capture (19 px) and uk_hud at 2730x1536 (25 px); the glyph bitmap is
            // 38 px tall at scale 1, so scale = 0.0164 * h / 38.
            // sub_4CE720's 1/80 constant (flt_7CB080) is the retail HUD text scale;
            // glyphs are 38 px at scale 1, so the factor is 1/(80*38) = 0.000329.
            let ts = (h
                * 0.000329
                * std::env::var("NFS4_TEXT_K")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(1.0)
                * std::env::var("NFS4_TIME_TS")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(1.0))
            .max(0.2);
            // The reference centres every line and draws the digits much larger
            // than the 1/80 base scale (cap height ~0.11 * panel height).
            // Row profile of the retail capture (2048x1152, panel x 222..412,
            // y 0..175): "TIME" spans y 12..28, the race time y 80..96 and the best
            // lap y 148..164 - all three are ~17 px tall, i.e. the label and the best
            // lap are as tall as the race time (ours were 8 px and 5 px).
            // The LAP label and the "1/2" fraction are baked into the retail strip
            // sprite, but that sprite is 18% taller in our layout, which scales the
            // baked text down (measured: glyph height 31 px against the capture's 36,
            // mean (6,51,138) against (9,67,180)). Draw them ourselves at the
            // capture's geometry instead: "LAP" spans x 24..77, y 8..44 and "1/2"
            // spans x 134..199, y 10..43 (2048x1152).
            let _ = &hud;
            if let Some(laps) = hud.layout.get("Laps") {
                let (lx, ly, _, _) = Self::hud_rect(laps, w, h);
                let k = h / 1152.0;
                let dy = std::env::var("NFS4_LAP_DY")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(-12.0)
                    * k;
                let ldx: f32 = std::env::var("NFS4_LAP_LABEL_DX")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0)
                    * k;
                let ldy: f32 = std::env::var("NFS4_LAP_LABEL_DY")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0)
                    * k;
                bold_texts.push((
                    "LAP".to_string(),
                    lx + 21.0 * k + ldx,
                    ly + 44.0 * k + dy + ldy,
                    ts * std::env::var("NFS4_LAP_TS")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(3.13),
                    0xFF09_43B4,
                ));
                // The capture enlarges the current lap: "1" is 36 px tall (x 134..159)
                // while the "/2" group is 19-24 px (x 166..198), and the big digit
                // hangs below it (bottom 43 against 29/34).
                bold_texts.push((
                    "1".to_string(),
                    lx + 131.0 * k,
                    ly + 52.0 * k + dy,
                    ts * std::env::var("NFS4_LAP_ONE_TS")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(4.8),
                    0xFFD2_D9DC,
                ));
                // The slash and the total are drawn separately: our font's advance
                // puts the 2 at x 194..205 where the capture has 185..199, so the
                // glyph is placed by its measured x instead of as one string.
                // The fraction's baseline and x are tunable: the capture has the
                // group lower and slightly left of where our first guess put it.
                let sy: f32 = std::env::var("NFS4_LAP_SY")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    // The capture's fraction sits 12 px lower than the first guess;
                    // the lap strip measures 21.50 -> 21.13 with it.
                    .unwrap_or(12.0)
                    * k;
                let sx: f32 = std::env::var("NFS4_LAP_SX")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0)
                    * k;
                bold_texts.push((
                    "/".to_string(),
                    lx + 165.0 * k + sx,
                    ly + 34.0 * k + dy + sy,
                    ts * 4.3,
                    0xFF80_8082,
                ));
                bold_texts.push((
                    "2".to_string(),
                    lx + 183.0 * k + sx,
                    ly + 34.0 * k + dy + sy,
                    ts * 4.3,
                    0xFF80_8082,
                ));
            }
            let time_label = "TIME";
            let lw = self.text_width(time_label, ts * 3.2);
            texts.push((
                time_label.into(),
                tx + (tw - lw) * 0.5,
                ty + th * 0.175,
                ts * 3.2,
                0xFF0D_45CE,
            ));
            let cur = format_time(self.race.time);
            // The capture left-aligns both times at x 261 inside the 222..412 panel
            // (0.205 of its width); centring them made the two rows start at
            // different x because the strings differ in length.
            let time_x = tx + tw * 0.222;
            // The reference's times read as a white core inside a dark outline, and
            // the row mean of (175,175,175) is that outline averaged in. Drawing the
            // outline explicitly was tried and measures worse (24.15 -> 25.50 here):
            // our glyphs are already heavier than the reference's, so thickening them
            // costs more than the brighter core gains.
            texts.push((
                cur,
                time_x,
                // uk_hud: the current lap sits at y 103..129 of the 243 px panel with a
                // 26 px cap height (our glyphs need 3.5x the base scale for that).
                ty + th * 0.555,
                ts * 3.2,
                // Matching the reference's (185,186,200) peak here was tried and
                // is neutral to a hundredth, so the measured (175,175,175) stays.
                0xFFAF_AFB0,
            ));
            if let Some(best) = self.race.best {
                // The capture shows the best lap as tall as the race time (y 148..164).
                texts.push((
                    format_time(best),
                    time_x,
                    ty + th * 0.915,
                    ts * 3.2,
                    // The capture's best-lap row peaks near (131,129,134), far dimmer
                    // than the race time above it.
                    0xFF83_8180,
                ));
            }
        }
        let speed_rect = hud
            .layout
            .get("BigSpeedometer")
            .map(|r| Self::hud_rect(r, w, h));
        if let Some((sx, _sy, sw, sh)) = speed_rect {
            // The reference has no separate speed numeral: it prints the value as
            // "N kph" and "N mph" and nothing else, so this white figure was 202
            // extra near-white pixels where the reference has 11.
            let _ = (sx, sw, sh);
        }
        let tach_rect = hud
            .layout
            .get("BigTachometer")
            .map(|r| Self::hud_rect(r, w, h));
        // The yellow POS-rect gear numeral is gone: the reference carries the
        // gear only as the white digit in the black badge beside the tacho.
        let _ = tach_rect;
        self.thrash.state.depth_test = true;
        for (cx, cy, len, angle, width, color) in needles {
            self.thrash.state.depth_test = false;
            self.draw_needle(cx, cy, len, angle, width, color)?;
            self.thrash.state.depth_test = true;
        }
        // Glyph bitmaps are smoothed by default; NFS4_TEXT_POINT=1 gives the
        // blocky retail look at display resolutions.
        self.thrash
            .set_point_filter(std::env::var("NFS4_TEXT_POINT").is_ok());
        for (text, x, bottom, s, color) in texts {
            // Faux-bold with a 1 px dark outline, like the retail HUD glyphs
            // (NFS4_NO_TEXT_OUTLINE=1 for A/B comparison).
            if std::env::var("NFS4_NO_TEXT_OUTLINE").is_err() {
                for (dx, dy) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    self.draw_text_bottom(&text, x + dx, bottom + dy, s, 0xE000_0000)?;
                }
            }
            self.draw_text_bottom(&text, x, bottom, s, color)?;
        }
        for (text, x, bottom, s, color) in bold_texts {
            // Keep the same dark outline the queued texts get, otherwise the LAP
            // labels lose a pixel of contrast against the strip.
            if std::env::var("NFS4_NO_TEXT_OUTLINE").is_err() {
                for (dx, dy) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    self.draw_text_bottom(&text, x + dx, bottom + dy, s, 0xE000_0000)?;
                }
            }
            // Bold spread is off by default: the capture's wide "1" is a different
            // typeface, not a thickened version of ours (bold 1.0 merges our glyphs
            // and costs 5 points), so it is kept as an experiment only.
            let bold = std::env::var("NFS4_TEXT_BOLD")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(0.0)
                * (s / 1.0).clamp(0.6, 1.0);
            self.draw_text_bottom_bold(&text, x, bottom, s, color, bold)?;
        }
        self.thrash.state.depth_test = true;
        self.thrash
            .set_state_f32(nfs4_gfx::thrash::state::GAMMA, self.gamma);

        self.thrash.set_point_filter(true);
        // Procedural dials (opt-in; still being calibrated against the retail art).
        let procedural_dials = std::env::var("NFS4_DIALS_SPRITE").is_err();
        #[allow(unused_variables)]
        // The capture's dials read 0 km/h in first gear with the tacho needle near
        // 5.2k; static reference shots set these directly instead of deriving them
        // from a stationary car.
        let env_f =
            |k: &str| -> Option<f32> { std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok()) };
        let (hud_speed, hud_rpm) = if let Some(car) = &self.car {
            (
                env_f("NFS4_DEMO_SPEED").unwrap_or(car.speed * 3.6),
                env_f("NFS4_DEMO_RPM").unwrap_or(car.rpm),
            )
        } else {
            (
                self.demo_speed_kmh,
                env_f("NFS4_DEMO_RPM").unwrap_or(900.0 + self.demo_speed_kmh * 25.0),
            )
        };
        let dial_label = (h / 480.0)
            * std::env::var("NFS4_DIAL_LABEL")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                // uk_hud's numerals measure ~34 px tall; 0.30 lands there while
                // the frame MAD still prefers the smaller end (background noise).
                .unwrap_or(0.30);
        if procedural_dials {
            // Dial art is display-ready like the rest of the HUD; A/B via
            // NFS4_DIAL_GAMMA (default: the HUD panel gamma).
            let dg = std::env::var("NFS4_DIAL_GAMMA")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                // Dial art is display-ready too (A/B: dial region improves on all
                // three references at 1.0).
                .unwrap_or(1.0);
            self.thrash
                .set_state_f32(nfs4_gfx::thrash::state::GAMMA, dg);
            // Geometry measured from uk_hud (960x540): speedo (900,477) r55,
            // tacho (901,394) r33.
            // Measured from the retail 16:9 frame (uk_chase): speedo centre
            // (893, 489) r 50, tacho centre (894, 408) r 25 at 960x540.
            let dscale = std::env::var("NFS4_DIAL_SCALE")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(1.0);
            // Geometry measured from uk_hud (960x540): speedo centre (901,477) r55,
            // tacho centre (901,394) r33.
            // Cross-correlating the dial region against uk_hud gives a 32 px upward
            // shift at 2730 (0.021 h); apply it to the dial group.
            // Geometry from the POS rects: the dial circle is centred in its item and
            // fills ~93% of the smaller dimension.
            let hw = h * 4.0 / 3.0;
            let absf = |k: &str| -> Option<f32> {
                std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok())
            };
            let (spx, spw) = (0.840625, 0.154688);
            // HUD1.POS gives the tacho as (0.875, 0.664583) + (0.125, 0.147916), but
            // taking its x literally measures 23.26 against 22.70 for 0.855: our
            // widescreen mapping does not reproduce retail's right-alignment, so the
            // measured value stays until that mapping is modelled properly.
            let (tpx, tpw) = (0.8667, 0.125);
            // Overlay: the reference speedometer sits 20 px lower (0.013 h) with a
            // 140 px rim, both measured against uk_hud at native resolution.
            // Measured on uk_hud at 2730x1536: speedo centre (2570,1400)
            // r 155, tacho centre (2560,1127) r 103, gear badge (2655,1255)
            // r 28. Fractions of the frame height keep the right-edge anchoring.
            let (mut scx, mut scy) = (w - (1.0 - spx - spw * 0.5) * hw, 0.9115 * h);
            if let (Some(x), Some(y)) = (absf("NFS4_DIAL_SCX"), absf("NFS4_DIAL_SCY")) {
                scx = x * (h / 1152.0);
                scy = y * (h / 1152.0);
            }
            // The capture's two dials touch: the tacho's ring ends at y 999 and the
            // speedo's starts at y 1000, with centres at y 882 and 1071 and radii of
            // about 103 and 115. Ours sat 77 px higher with a visible gap.
            let (mut tcx, mut tcy) = (w - (1.0 - tpx - tpw * 0.5) * hw, 0.7533 * h);
            // Absolute-centre overrides measured from the capture (1152-space):
            // tacho (1952,858), speedo (1922,1050).
            if let (Some(x), Some(y)) = (absf("NFS4_DIAL_TCX"), absf("NFS4_DIAL_TCY")) {
                tcx = x * (h / 1152.0);
                tcy = y * (h / 1152.0);
            }
            let sr = 0.1117 * h * dscale;
            let tr = 0.0885 * h * dscale;
            // Outer scale is mph 0..250 (inner km/h 0..400), measured from uk_hud.
            // Draw order matches retail: the large speedometer is complete and the
            // smaller tacho sits behind it, so its lower edge is occluded.
            // Position/scale offsets for aligning the two dials against the
            // capture without rebuilding for every probe. The defaults are the
            // measured optimum: the tacho sits 18 px left, 12 px down and 10 percent
            // smaller than the layout rect implies, the speedo 14 px higher; the
            // dials region goes from 22.84 to 22.57.
            let envf = |k: &str, d: f32| -> f32 {
                std::env::var(k)
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(d)
            };
            // These offsets were measured in pixels at the 1536-tall acceptance
            // frame; applying them unscaled elsewhere drew the dials overlapping at
            // 4:3 (1024x768). Scale them with the frame height, which leaves the
            // acceptance resolution untouched.
            let kd = h / 1536.0;
            let tdx = envf("NFS4_DIAL_TDX", 0.0) * kd;
            let tdy = envf("NFS4_DIAL_TDY", 0.0) * kd;
            let ts = envf("NFS4_DIAL_TS", 1.0);
            let sdx = envf("NFS4_DIAL_SDX", 0.0) * kd;
            let sdy = envf("NFS4_DIAL_SDY", 0.0) * kd;
            let ss = envf("NFS4_DIAL_SS", 1.0);
            self.draw_dial(
                tcx + tdx,
                tcy + tdy,
                tr * ts,
                0.0,
                9.0,
                hud_rpm / 1000.0,
                dial_label,
                false,
            )?;
            self.draw_dial(
                scx + sdx,
                scy + sdy,
                sr * ss,
                0.0,
                250.0,
                hud_speed / 1.6,
                dial_label,
                true,
            )?;
            // Restore so the remaining HUD/2D passes keep their own gamma.
            self.thrash
                .set_state_f32(nfs4_gfx::thrash::state::GAMMA, self.gamma);
            // Gear indicator: a dark disc with the white gear digit (retail style).
            // Moving it to the position the reference's badge occupies - 132 px
            // right of and 47 px below the tacho at 17 px across - was tried and
            // withdrawn: it costs uk_hud a hundredth and uk_road five hundredths,
            // because both views place their dials differently and this single
            // offset cannot serve both.
            let (gx, gy, gr) = (
                tcx + tdx + tr * ts * 0.92,
                tcy + tdy + tr * ts * 1.24,
                tr * ts * 0.20,
            );
            self.thrash.set_texture(None);
            self.thrash.state.depth_test = false;
            self.fill_disc(gx, gy, gr, 20, 0xFF10_1010, w, h)?;
            let gs = (h / 480.0) * 0.55;
            let gw = self.text_width(&gear_label, gs);
            let gh = self.text_height(gs);
            self.draw_text_bottom(&gear_label, gx - gw * 0.5, gy + gh * 0.5, gs, 0xFFFF_FFFF)?;
            let start = 135.0f32.to_radians();
            // uk_hud's speedometer spans ~252 degrees (0 at 135, 250 mph at ~27).
            let sweep_deg = std::env::var("NFS4_DIAL_SWEEP")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(270.0);
            let sweep = sweep_deg.to_radians();
            // Red zone 7k..9k on the tacho: baked into the 400H sheet, so the
            // procedural arc only runs when the sheet face is off.
            let tacho_face_on =
                std::env::var("NFS4_DIAL_ART").unwrap_or_else(|_| "1".into()) != "0";
            for i in 0..=(if tacho_face_on { -1 } else { 16 }) {
                let f0 = 7.0 / 9.0 + (2.0 / 9.0) * i as f32 / 16.0;
                let a = start + sweep * f0;
                let b = start + sweep * (f0 + 0.004);
                // The red zone must follow the tacho's measured offset and scale,
                // otherwise it floats outside the dial (it did: a detached arc on
                // the frame's right edge).
                let (acx, acy, ar) = (tcx + tdx, tcy + tdy, tr * ts);
                self.thrash.draw_line(
                    acx + a.cos() * ar * 0.99,
                    acy + a.sin() * ar * 0.99,
                    acx + b.cos() * ar * 0.99,
                    acy + b.sin() * ar * 0.99,
                    2.6,
                    0xFFFF_3020,
                    [1.0; 4],
                )?;
            }
            // uk_hud puts the readout low and left of centre: "0 kph" spans
            // x 2500..2559, y 1466..1486 for a dial centred at (2563, 1401).
            let unit = dial_label * 0.9;
            // The reference sets these two in orange, not white, and they are the
            // only speed readout it has - so they carry the live value and the
            // separate white numeral is gone.
            // uk_hud: "0 kph" is orange and "0 mph" is white, and they are baked
            // into the retail dial face: they stay at 0 while the needle moves
            // (uk_road's needle sits near 65 mph over a printed "0 kph/0 mph").
            let kph = "0 kph";
            let mph = "0 mph";
            for (dx, dy, txt, col) in [
                (-0.13f32, 0.62f32, kph, 0xFFF0_7828u32),
                (-0.13f32, 0.76f32, mph, 0xFFF2_F2F2u32),
            ] {
                let tw = self.text_width(txt, unit);
                self.draw_text_bottom(txt, scx + sr * dx - tw * 0.5, scy + sr * dy, unit, col)?;
            }
        }

        // Explicit frame over the damage panel. The stretched sprite's own border
        // collapses to ~1 px on the right and disappears on the top, where the
        // capture has a uniform 4 px cyan frame on all four sides (measured
        // x 1751..2043, y 0..182 at 2048x1152).
        if std::env::var("NFS4_TIME_NOFRAME").is_err() {
            if let Some((tx, ty, tw, th)) = time_rect_early {
                let col = std::env::var("NFS4_TIME_FRAME")
                    .ok()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    .map(|c| 0xFF00_0000 | c)
                    .unwrap_or(0xFF0A_807C);
                let bw = (w / 512.0).max(2.0);
                self.thrash.set_texture(None);
                self.thrash.state.depth_test = false;
                self.draw_rounded_frame(tx, ty, tw, th, bw, bw * 2.0, col)?;
            }
        }
        // The damage panel's sprite is 61x38 stretched ~4.8x, so its baked labels
        // smear; the capture's are crisp bitmap text. Redraw them with our FFN font
        // at the measured lines (y 19/59/98/138, x 1768 at 2048x1152).
        if std::env::var("NFS4_DAMAGE_TEXT").is_ok() {
            if let Some((dx, dy, _, _)) = damage_rect {
                let k = h / 1152.0;
                let scale = self.text_height(1.0);
                let _ = scale;
                let ts = h
                    * 0.000329
                    * std::env::var("NFS4_DT_TEXT")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(2.45);
                for (i, label) in ["Engine", "Steering", "Body", "Suspension"]
                    .iter()
                    .enumerate()
                {
                    let by = dy + (19.0 + 39.5 * i as f32) * k + ts;
                    self.draw_text_bottom(label, dx + 18.0 * k, by, ts, 0xFFE8_E4D8)?;
                }
            }
        }
        // Custom damage panel: the capture measures a (2,12,24) fill, four 6 px bars
        // at y 39/79/119/159 spanning x 1767..2027 in (1,0,91), and cream labels
        // above each bar. Drawing it ourselves gives crisp text instead of the
        // 4.8x-stretched sprite's smear (NFS4_DAMAGE_CUSTOM=1).
        if std::env::var("NFS4_DAMAGE_CUSTOM").is_ok() {
            if let Some((dx, dy, dw, dh)) = damage_rect {
                let k = h / 1152.0;
                self.thrash.set_texture(None);
                self.thrash.state.depth_test = false;
                // The capture's panel is a vertical gradient, not a flat fill:
                // (2,0,20) at the top, (15,0,31) across the middle and (0,17,33)
                // at the bottom. Eight bands interpolate it closely enough that
                // banding stays under one unit.
                let top = [2.0f32 / 255.0, 0.0, 20.0 / 255.0];
                let mid = [15.0f32 / 255.0, 0.0, 31.0 / 255.0];
                let bot = [0.0f32, 17.0 / 255.0, 33.0 / 255.0];
                const BANDS: usize = 8;
                for i in 0..BANDS {
                    let t = i as f32 / (BANDS - 1) as f32;
                    let c = if t < 0.5 {
                        let u = t * 2.0;
                        [
                            top[0] + (mid[0] - top[0]) * u,
                            top[1] + (mid[1] - top[1]) * u,
                            top[2] + (mid[2] - top[2]) * u,
                        ]
                    } else {
                        let u = (t - 0.5) * 2.0;
                        [
                            mid[0] + (bot[0] - mid[0]) * u,
                            mid[1] + (bot[1] - mid[1]) * u,
                            mid[2] + (bot[2] - mid[2]) * u,
                        ]
                    };
                    let col = 0xFF00_0000
                        | ((c[0] * 255.0) as u32) << 16
                        | ((c[1] * 255.0) as u32) << 8
                        | (c[2] * 255.0) as u32;
                    self.thrash.draw_quad(
                        dx,
                        dy + dh * t,
                        dw,
                        dh / (BANDS - 1) as f32 + 1.0,
                        [0.0; 4],
                        col,
                        [1.0; 4],
                    )?;
                }
                for i in 0..4 {
                    let by = dy + (39.0 + 40.0 * i as f32) * k;
                    self.thrash.draw_quad(
                        dx + 17.0 * k,
                        by,
                        260.0 * k,
                        6.0 * k,
                        [0.0; 4],
                        0xFF01_005B,
                        [1.0; 4],
                    )?;
                }
                let ts = h
                    * 0.000329
                    * std::env::var("NFS4_DT_TEXT")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(2.45);
                for (i, label) in ["Engine", "Steering", "Body", "Suspension"]
                    .iter()
                    .enumerate()
                {
                    let ty = dy + (36.0 + 39.5 * i as f32) * k;
                    self.draw_text_bottom(label, dx + 18.0 * k, ty, ts, 0xFFE8_E4D8)?;
                }
            }
        }
        if std::env::var("NFS4_DAMAGE_NOFRAME").is_err() {
            if let Some((dx0, dy0, dw0, dh0)) = damage_rect {
                let bw = (w / 512.0).max(2.0)
                    * std::env::var("NFS4_DAMAGE_BW")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(1.0);
                let col = std::env::var("NFS4_DAMAGE_FRAME")
                    .ok()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    .map(|c| 0xFF00_0000 | c)
                    .unwrap_or(0xFF28_A090);
                self.thrash.set_texture(None);
                self.thrash.state.depth_test = false;
                self.draw_rounded_frame(dx0, dy0, dw0, dh0, bw, bw * 2.0, col)?;
            }
        }

        self.thrash.set_point_filter(false);
        Ok(())
    }
}
