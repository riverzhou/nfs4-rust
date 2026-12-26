use super::*;

impl Engine {

    /// Load the frontend title artwork for main menus.
    pub fn load_menu_background(&mut self, data: &GameData, language: &str) -> Result<()> {
        self.load_menu_background_for(data, language, "")
    }

    /// Pick the frontend artwork for a page: title art for main menus, the
    /// MMNU backgrounds for option screens.
    pub fn load_menu_background_for(
        &mut self,
        data: &GameData,
        language: &str,
        page: &str,
    ) -> Result<()> {
        let upper = page.to_ascii_uppercase();
        let main = upper.is_empty() || upper.starts_with("MAIN");
        let (archive, wanted) = if main {
            let letter = match language.to_ascii_uppercase().as_str() {
                "FRE" => "F",
                "GER" => "G",
                "ITA" => "I",
                "SPA" => "S",
                "SWE" => "W",
                _ => "E",
            };
            (format!("DATA/FEART/TITLE_{letter}.QFS"), "back".to_string())
        } else {
            let bg = match upper.as_str() {
                p if p.starts_with("CAR") => "cigb",
                p if p.starts_with("CED") => "crbg",
                _ => "gnbg",
            };
            ("DATA/FEART/MMNU.QFS".to_string(), bg.to_string())
        };
        let bytes = data.read(&archive)?;
        let raw = nfs4_vfs::decompress_qfs(&bytes).map_err(|e| anyhow::anyhow!("QFS: {e}"))?;
        let fsh = nfs4_assets::fsh::parse(&raw)?;
        let image = fsh
            .images
            .iter()
            .flatten()
            .find(|i| i.name.eq_ignore_ascii_case(&wanted))
            .or_else(|| fsh.images.iter().flatten().next());
        if let Some(img) = image {
            let tex = self
                .thrash
                .alloc_texture(img.width, img.height, &img.rgba)?;
            self.menu_background = Some(tex);
            log::info!(
                "menu background {archive}: {wanted} {}x{}",
                img.width,
                img.height
            );
        }
        if archive.ends_with("MMNU.QFS") && self.menu_atlas.len() < 4 {
            for want in ["ib01", "ib02", "B_no", "B_hi", "plag"] {
                if let Some(img) = fsh
                    .images
                    .iter()
                    .flatten()
                    .find(|i| i.name.eq_ignore_ascii_case(want))
                {
                    if let Ok(tex) = self.thrash.alloc_texture(img.width, img.height, &img.rgba) {
                        self.menu_atlas.insert(want.to_string(), tex);
                    }
                }
            }
            log::info!(
                "menu button atlas: {:?}",
                self.menu_atlas.keys().collect::<Vec<_>>()
            );
        }
        Ok(())
    }

    /// Handle one discrete menu key; returns true when the menu consumed it.
    pub fn menu_key(&mut self, key: MenuKey) -> bool {
        let Some(page) = self.menu_page.as_mut() else {
            return false;
        };
        if page.widgets.is_empty() {
            return false;
        }
        if let Some(index) = page.list_edit {
            match key {
                MenuKey::Up => {
                    if let Some(w) = page.widgets.get_mut(index) {
                        if !w.options.is_empty() {
                            w.choice = (w.choice + w.options.len() - 1) % w.options.len();
                        }
                    }
                }
                MenuKey::Down => {
                    if let Some(w) = page.widgets.get_mut(index) {
                        if !w.options.is_empty() {
                            w.choice = (w.choice + 1) % w.options.len();
                        }
                    }
                }
                MenuKey::Confirm => {
                    if let Some(w) = page.widgets.get(index) {
                        self.pending_menu_choice = Some((w.listname.clone(), w.choice));
                    }
                    page.list_edit = None;
                }
                MenuKey::Cancel => page.list_edit = None,
                _ => {}
            }
            return true;
        }
        match key {
            MenuKey::Up | MenuKey::Down => {
                let step = if key == MenuKey::Up {
                    page.widgets.len() - 1
                } else {
                    1
                };
                page.selected = (page.selected + step) % page.widgets.len();
            }
            MenuKey::Left | MenuKey::Right => {
                if let Some(w) = page.widgets.get_mut(page.selected) {
                    if w.kind == "slider" {
                        let delta = if matches!(key, MenuKey::Left) {
                            -0.05
                        } else {
                            0.05
                        };
                        w.percent = (w.percent + delta).clamp(0.0, 1.0);
                        self.pending_slider = Some((w.codelink.clone(), w.percent));
                        return true;
                    }
                }
                if let Some(w) = page.widgets.get_mut(page.selected) {
                    if w.kind == "slider" {
                        let delta = if key == MenuKey::Left { -0.05 } else { 0.05 };
                        w.percent = (w.percent + delta).clamp(0.0, 1.0);
                    }
                }
            }
            MenuKey::Confirm => {
                if let Some(w) = page.widgets.get(page.selected) {
                    if !w.options.is_empty() {
                        page.list_edit = Some(page.selected);
                        return true;
                    }
                    let link = w.codelink.clone();
                    let next = w.nextmenu.clone();
                    log::info!(
                        "menu activate: {} ({}) codelink={link} nextmenu={next} list={}",
                        w.label,
                        w.kind,
                        w.listname
                    );
                    let mut targets = Vec::new();
                    if !next.is_empty() {
                        targets.push(format!("DATA/MENUS/{}.MNU", next.to_ascii_uppercase()));
                    }
                    targets.extend(menu_target_pages(&link));
                    let lower = w.label.to_ascii_lowercase();
                    if link.eq_ignore_ascii_case("exitprogram")
                        || link.eq_ignore_ascii_case("PSE_QUITBUTTON")
                    {
                        self.quit_requested = true;
                        return true;
                    }
                    if link.eq_ignore_ascii_case("PSE_RESTARTBUTTON") {
                        if let Err(e) = self.restart_race() {
                            log::warn!("restart failed: {e:#}");
                        }
                        return true;
                    }
                    if link.eq_ignore_ascii_case("SAVE_REPLAY") {
                        log::info!("save replay requested (not implemented yet)");
                        return true;
                    }
                    if lower == "resume"
                        || lower == "continue"
                        || lower == "back"
                        || lower == "done"
                        || lower == "cancel"
                        || link.eq_ignore_ascii_case("escape")
                    {
                        self.menu_page = None;
                        self.menu_lines.clear();
                        return true;
                    }
                    if let Some(data) = self.menu_data.clone() {
                        for page_path in targets {
                            if data.read(&page_path).is_err() {
                                continue;
                            }
                            self.menu_page = None;
                            if let Err(e) = self.load_menu_page(&data, &page_path) {
                                log::warn!("menu navigation failed: {e:#}");
                            }
                            break;
                        }
                    }
                }
            }
            MenuKey::Cancel => {
                self.menu_page = None;
                self.menu_lines.clear();
            }
        }
        true
    }

    /// Apply an option-list choice to the running game (persistence to YAML is
    /// still TODO for the fields that are not exposed as config yet).
    pub(crate) fn apply_menu_choice(&mut self, list: &str, choice: usize) {
        if let Some(off) = nfs4_assets::menulists::option_offset(list) {
            if let Some(cfg) = self.config_dat.as_mut() {
                cfg.set_u32(off, choice as u32);
            }
        }
        match list.to_ascii_lowercase().as_str() {
            "foglist" => {
                self.fog_enabled = choice != 0;
                self.set_gpu_fog(true);
                log::info!("menu: fog -> {} (choice {choice})", self.fog_enabled);
            }
            "hudonofflist" => {
                self.show_hud = choice == 0;
                log::info!("menu: hud -> {}", self.show_hud);
            }
            "widescreen" => {
                self.widescreen = choice != 0;
                log::info!("menu: widescreen -> {}", self.widescreen);
            }
            "lensflare" => {
                self.lens_flare = choice != 0;
                log::info!("menu: lens flare -> {}", self.lens_flare);
            }
            "enginesound" => {
                self.engine_sound_on = choice != 0;
                log::info!("menu: engine sound -> {}", self.engine_sound_on);
            }
            "camera1" | "camera2" | "camera3" | "camera4" => {
                self.camera_mode = choice.min(6) as u32;
                log::info!("menu: camera preset -> {}", self.camera_mode);
            }
            "opponentlist" => {
                self.show_opponent_list = choice != 0;
                log::info!("menu: opponent list -> {}", self.show_opponent_list);
            }
            "speedolist" | "speedolist2" => {
                self.hud_speedo = choice != 0;
            }
            "tachlist" => {
                self.hud_tach = choice != 0;
            }
            "maplist" => {
                self.hud_map = choice != 0;
            }
            "rearviewlist" => {
                self.hud_mirror = choice != 0;
            }
            "splittimelist" => {
                self.hud_times = choice != 0;
            }
            "hudDamageList" | "huddmagelist" => {
                self.hud_damage = choice != 0;
            }
            "copradarlist" => {
                self.hud_cop = choice != 0;
            }
            other => log::info!("menu: {other} = {choice} (not mapped to config yet)"),
        }
    }

    /// Show a full-screen text overlay (empty = no menu).
    pub fn set_menu(&mut self, lines: Vec<String>) {
        self.menu_lines = lines;
    }

    pub fn menu_active(&self) -> bool {
        !self.menu_lines.is_empty() || self.menu_page.is_some()
    }

    pub(crate) fn text_width(&self, text: &str, scale: f32) -> f32 {
        let Some(hud) = &self.hud else { return 0.0 };
        let Some(font) = &hud.font else { return 0.0 };
        text.chars()
            .filter_map(|c| font.ffn.glyph(c))
            .map(|g| (g.advance.max(g.width).max(1) as f32 + 1.0) * scale)
            .sum()
    }

    /// Draw text anchored at its **bottom** edge (y = bottom of the glyph box).
    pub(crate) fn draw_text_bottom(
        &mut self,
        text: &str,
        x: f32,
        bottom: f32,
        scale: f32,
        color: u32,
    ) -> Result<()> {
        self.draw_text_bottom_bold(text, x, bottom, scale, color, 0.0)
    }

    /// Draw text with an optional bold spread.
    ///
    /// The retail HUD's large labels ("LAP", the "1/2" fraction) are noticeably
    /// heavier than our FFN glyphs: the capture's `1` is 26 px wide where ours is
    /// 14. `bold` is the extra horizontal/vertical reach in pixels; the glyph is
    /// stamped at the centre plus a ring of offsets, which thickens the strokes
    /// without changing the letterforms' positions.
    pub(crate) fn draw_text_bottom_bold(
        &mut self,
        text: &str,
        x: f32,
        bottom: f32,
        scale: f32,
        color: u32,
        bold: f32,
    ) -> Result<()> {
        let y = bottom - self.text_height(scale);
        if bold <= 0.0 {
            return self.draw_text(text, x, y, scale, color);
        }
        let r = bold.round().max(1.0);
        let mut offsets = vec![(0.0f32, 0.0f32)];
        for i in 0..8 {
            let a = std::f32::consts::TAU * i as f32 / 8.0;
            offsets.push((a.cos() * r, a.sin() * r));
        }
        for (dx, dy) in offsets {
            self.draw_text(text, x + dx, y + dy, scale, color)?;
        }
        Ok(())
    }

    /// Cap height used to vertically centre text inside a button capsule.
    pub(crate) fn text_height(&self, scale: f32) -> f32 {
        let Some(hud) = &self.hud else { return 0.0 };
        let Some(font) = &hud.font else { return 0.0 };
        font.ffn
            .glyph('A')
            .map(|g| g.height as f32 * scale)
            .unwrap_or(scale * 8.0)
    }

    /// Vertical position of a label inside an 18 px capsule.
    pub(crate) fn menu_text_y(&self, ly: f32, sy: f32, scale: f32) -> f32 {
        let th = self.text_height(scale);
        let top = ly - 3.0 * sy;
        let h = 18.0 * sy;
        let base = match self.menu_text_align {
            0 => top + 1.0 * sy,
            2 => top + h - th - 1.0 * sy,
            _ => top + (h - th) * 0.5,
        };
        base + self.menu_text_bias * sy
    }

    pub(crate) fn draw_menu(&mut self, w: f32, h: f32) -> Result<()> {
        if let Some(page) = self.menu_page.take() {
            self.thrash.state.depth_test = false;
            // Retail keeps the menu on the bilinear path (point sampling makes
            // the 640x480 art alias badly), unlike the HUD sprites.
            self.thrash.set_point_filter(false);
            if let Some(bg) = self.menu_background {
                self.thrash.set_texture(Some(bg));
                self.thrash.draw_quad(
                    0.0,
                    0.0,
                    w,
                    h,
                    [0.0, 0.0, 1.0, 1.0],
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
            }
            self.thrash.set_texture(None);
            self.thrash
                .draw_quad(0.0, 0.0, w, h, [0.0; 4], 0x6A00_0000, [1.0; 4])?;

            let sx = w / 640.0;
            let sy = h / 480.0;
            if !page.title.is_empty() {
                let tscale = (h / 480.0) * 1.0;
                let tw = self.text_width(&page.title, tscale);
                self.draw_text_bottom(&page.title, (w - tw) * 0.5, 52.0 * sy, tscale, 0xFFFF_D040)?;
            }

            // Two-column layout: labels left, values right, one row per distinct
            // MNU y (buttons/cascades often share a y and collide otherwise).
            let scale = (h / 480.0) * 0.95;
            let rows: Vec<&MenuWidget> = page.widgets.iter().collect();
            let is_footer = |label: &str| {
                matches!(
                    label.to_ascii_lowercase().as_str(),
                    "done" | "cancel" | "back" | "exit game" | "options" | "quit"
                )
            };
            let list_idx: Vec<usize> = rows
                .iter()
                .enumerate()
                .filter(|(_, w)| !is_footer(&w.label))
                .map(|(i, _)| i)
                .collect();
            let foot_idx: Vec<usize> = rows
                .iter()
                .enumerate()
                .filter(|(_, w)| is_footer(&w.label))
                .map(|(i, _)| i)
                .collect();
            // Vertically centre the option list between the title and the
            // footer buttons (the original page centres its list, it is not
            // top-aligned).
            // Bottom-anchor the list just above the footer row (the block reads
            // as aligned to the bottom of the page, not the top).
            let step = (34.0f32).min(300.0 / list_idx.len().max(1) as f32);
            let total_h = step * (list_idx.len().saturating_sub(1)) as f32;
            let start_y = 424.0 - total_h;
            for (pos, &index) in list_idx.iter().enumerate() {
                let w = rows[index];
                let y = start_y + step * pos as f32;
                let selected = index == page.selected;
                let ly = y * sy;
                let bar = if selected { "ib02" } else { "ib01" };
                if let Some(tex) = self.menu_atlas.get(bar).copied() {
                    self.thrash.set_texture(Some(tex));
                    self.thrash.draw_quad(
                        36.0 * sx,
                        ly - 3.0 * sy,
                        252.0 * sx,
                        18.0 * sy,
                        [0.0, 0.0, 1.0, 1.0],
                        0xFFFF_FFFF,
                        [1.0; 4],
                    )?;
                    let cap = if selected { "B_hi" } else { "B_no" };
                    if let Some(ctex) = self.menu_atlas.get(cap).copied() {
                        self.thrash.set_texture(Some(ctex));
                        self.thrash.draw_quad(
                            40.0 * sx,
                            ly + 0.5 * sy,
                            10.0 * sx,
                            12.0 * sy,
                            [0.0, 0.0, 1.0, 1.0],
                            0xFFFF_FFFF,
                            [1.0; 4],
                        )?;
                    }
                }
                let color = if selected { 0xFFFF_E060 } else { 0xFFFF_FFFF };
                // Retail menu text is the 18 px FFN bitmap upscaled with point
                // sampling, which stays crisp; bilinear makes it blurry.
                self.thrash.set_point_filter(true);
                // Top-anchored at the configurable capsule label position
                // (top/center/bottom + render.menu_text_bias).  This is the
                // same helper used by the footer buttons below.
                let text_y = self.menu_text_y(ly, sy, scale);
                self.draw_text(&w.label, 62.0 * sx, text_y, scale, color)?;
                let value = w.options.get(w.choice).cloned().unwrap_or_else(|| {
                    if w.kind == "slider" {
                        format!("{}%", (w.percent * 100.0).round() as i32)
                    } else {
                        String::new()
                    }
                });
                if w.kind == "slider" {
                    let bar_x = 470.0 * sx;
                    let bar_w = 120.0 * sx;
                    let bar_y = ly + 4.0 * sy;
                    self.thrash.set_texture(None);
                    self.thrash.draw_quad(
                        bar_x,
                        bar_y,
                        bar_w,
                        6.0 * sy,
                        [0.0; 4],
                        0xFF10_2030,
                        [1.0; 4],
                    )?;
                    self.thrash.draw_quad(
                        bar_x,
                        bar_y,
                        bar_w * w.percent.clamp(0.0, 1.0),
                        6.0 * sy,
                        [0.0; 4],
                        if selected { 0xFFFF_E060 } else { 0xFF40_C0E0 },
                        [1.0; 4],
                    )?;
                }
                if !value.is_empty() {
                    self.draw_text(&value, 336.0 * sx, text_y, scale, color)?;
                }
                self.thrash.set_point_filter(false);
            }
            // Footer buttons sit on one line at the bottom of the page.
            let foot_n = foot_idx.len().max(1) as f32;
            let fw = 160.0f32;
            let fgap = 16.0f32;
            let fx0 = 640.0 - 24.0 - (fw * foot_n + fgap * (foot_n - 1.0));
            for (pos, &index) in foot_idx.iter().enumerate() {
                let w = rows[index];
                let selected = index == page.selected;
                let bx = fx0 + pos as f32 * (fw + fgap);
                let ly = 450.0 * sy;
                let bar = if selected { "ib02" } else { "ib01" };
                if let Some(tex) = self.menu_atlas.get(bar).copied() {
                    self.thrash.set_texture(Some(tex));
                    self.thrash.draw_quad(
                        bx * sx,
                        ly - 4.0 * sy,
                        fw * sx,
                        20.0 * sy,
                        [0.0, 0.0, 1.0, 1.0],
                        0xFFFF_FFFF,
                        [1.0; 4],
                    )?;
                    let cap = if selected { "B_hi" } else { "B_no" };
                    if let Some(ctex) = self.menu_atlas.get(cap).copied() {
                        self.thrash.set_texture(Some(ctex));
                        self.thrash.draw_quad(
                            (bx + 4.0) * sx,
                            ly + 0.5 * sy,
                            10.0 * sx,
                            12.0 * sy,
                            [0.0, 0.0, 1.0, 1.0],
                            0xFFFF_FFFF,
                            [1.0; 4],
                        )?;
                    }
                }
                let color = if selected { 0xFFFF_E060 } else { 0xFFFF_FFFF };
                // Retail menu text is the 18 px FFN bitmap upscaled with point
                // sampling, which stays crisp; bilinear makes it blurry.
                self.thrash.set_point_filter(true);
                let text_y = self.menu_text_y(ly, sy, scale);
                self.draw_text(&w.label, (bx + 22.0) * sx, text_y, scale, color)?;
            }
            if let Some(index) = page.list_edit {
                if let Some(w) = rows.get(index) {
                    let ly = match list_idx.iter().position(|&i| i == index) {
                        Some(p) => (start_y + step * p as f32) * sy,
                        None => 450.0 * sy,
                    };
                    let x = 330.0 * sx;
                    for (k, opt) in w.options.iter().enumerate() {
                        let ty = ly + 18.0 * sy * (k as f32 + 1.0);
                        self.thrash.draw_quad(
                            x - 4.0 * sx,
                            ty - 2.0 * sy,
                            160.0 * sx,
                            18.0 * sy,
                            [0.0; 4],
                            if k == w.choice {
                                0x90FF_D040
                            } else {
                                0x9010_2030
                            },
                            [1.0; 4],
                        )?;
                        self.draw_text(opt, x, ty, scale, 0xFFFF_FFFF)?;
                    }
                }
            }
            self.menu_page = Some(page);
            return Ok(());
        }
        if self.menu_lines.is_empty() {
            return Ok(());
        }
        self.thrash.state.depth_test = false;
        self.thrash.set_texture(None);
        self.thrash
            .draw_quad(0.0, 0.0, w, h, [0.0; 4], 0xC800_0000, [1.0; 4])?;
        let scale = (h / 480.0) * 1.2;
        let lines: Vec<String> = self.menu_lines.clone();
        for (i, line) in lines.iter().enumerate() {
            let tw = self.text_width(line, scale);
            let x = (w - tw) * 0.5;
            let y = h * 0.32 + i as f32 * h * 0.09;
            let color = if i == 0 { 0xFFFF_D040 } else { 0xFFFF_FFFF };
            self.draw_text(line, x, y, scale, color)?;
        }
        self.thrash.state.depth_test = true;
        Ok(())
    }
}
