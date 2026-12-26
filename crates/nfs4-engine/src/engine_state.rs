use super::*;

impl Engine {

    /// Output gamma and optional alpha test (renderer states 46/36/64).
    /// Load a `.MNU` page (layout only; symbolic text ids are prettified for
    /// now because the id→string table lives in the original executable).
    pub fn load_menu_page(&mut self, data: &GameData, path: &str) -> Result<()> {
        self.menu_data = Some(data.clone());
        let bytes = data.read(path)?;
        let mnu = nfs4_assets::mnu::parse(&bytes)?;
        if self.texts.is_none() {
            let path = format!("DATA/TEXT/TEXT.{}", self.menu_language);
            if let Ok(bytes) = data.read(&path) {
                match nfs4_assets::text::parse(&bytes) {
                    Ok(t) => self.texts = Some(t),
                    Err(e) => log::warn!("TEXT.ENG parse failed: {e}"),
                }
            }
        }
        let mut widgets = Vec::new();
        for section in &mnu.sections {
            let kind = section.name.to_ascii_lowercase();
            if !matches!(kind.as_str(), "slider" | "button" | "cascade" | "text") {
                continue;
            }
            let label = match section.get("text") {
                Some(token) if token.starts_with("kEnum") => token[5..]
                    .trim()
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| self.texts.as_ref().and_then(|t| t.get(i)))
                    .map(str::to_string)
                    .unwrap_or_else(|| prettify_symbol(token)),
                Some(token) => prettify_symbol(token),
                None => section
                    .get("codelink")
                    .map(prettify_symbol)
                    .unwrap_or_default(),
            };
            let percent = section
                .get_f32("r0_val")
                .map(|v| if v <= 1.0 { v } else { v / 100.0 }.clamp(0.0, 1.0))
                .unwrap_or(0.5);
            let listname = section.get("listname").unwrap_or("").to_string();
            let options = nfs4_assets::menulists::option_ids(&listname)
                .map(|ids| {
                    ids.iter()
                        .filter_map(|id| self.texts.as_ref().and_then(|t| t.get(*id as usize)))
                        .map(str::to_string)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let choice = nfs4_assets::menulists::option_offset(&listname)
                .and_then(|off| self.config_dat.as_ref().map(|c| c.get_u32(off) as usize))
                .map(|v| v % options.len().max(1))
                .unwrap_or(0);
            widgets.push(MenuWidget {
                kind,
                x: section.get_f32("x").unwrap_or(0.0),
                y: section.get_f32("y").unwrap_or(0.0),
                label,
                percent,
                codelink: section.get("codelink").unwrap_or("").to_string(),
                nextmenu: section.get("nextmenu").unwrap_or("").to_string(),
                listname,
                options,
                choice,
            });
        }
        // MNU pages list a value/caption section right after each widget; drop
        // those so labels do not overlap in our simplified renderer.
        widgets.retain(|w| !w.label.contains(" is") && !w.label.ends_with('"'));
        let mut seen = std::collections::HashSet::new();
        widgets.retain(|w| seen.insert(w.label.to_ascii_lowercase()));
        widgets.sort_by(|a, b| {
            a.y.partial_cmp(&b.y)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal))
        });
        for (i, w) in widgets.iter().enumerate() {
            log::info!(
                "  [{i}] {} ({}) link={} next={} list={} opts={}",
                w.label,
                w.kind,
                w.codelink,
                w.nextmenu,
                w.listname,
                w.options.len()
            );
        }
        log::info!("menu page {path}: {} widgets", widgets.len());
        let selected = std::env::var("NFS4_MENU_SEL")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0usize)
            .min(widgets.len().saturating_sub(1));
        let title = widgets
            .iter()
            .find(|w| w.kind == "text" && !w.label.is_empty())
            .map(|w| w.label.clone())
            .unwrap_or_default();
        widgets.retain(|w| w.kind != "text");
        let selected = selected.min(widgets.len().saturating_sub(1));
        self.menu_page = Some(MenuPage {
            widgets,
            selected,
            list_edit: None,
            title,
        });
        Ok(())
    }

    /// Load `SAVEDATA/config.dat` bytes (original settings struct).
    pub fn set_config_dat(&mut self, bytes: &[u8]) -> Result<()> {
        self.config_dat = Some(nfs4_assets::savedata::ConfigDat::parse(bytes)?);
        self.fog_enabled = self
            .config_dat
            .as_ref()
            .map(|c| c.get_u32(nfs4_assets::savedata::offset::FOG) != 0)
            .unwrap_or(true);
        self.engine_sound_on = self
            .config_dat
            .as_ref()
            .map(|c| c.get_u32(nfs4_assets::savedata::offset::SFX_LEVEL) != 0)
            .unwrap_or(true);
        self.camera_mode = 0;
        let sfx = self
            .config_dat
            .as_ref()
            .map(|c| c.get_u32(nfs4_assets::savedata::offset::SFX_LEVEL))
            .unwrap_or(2)
            .min(2);
        self.sfx_scale = [0.5, 0.75, 1.0][sfx as usize];
        if let Some(cfg) = &self.config_dat {
            let v = |off: usize| cfg.get_u32(off).min(127) as f32 / 127.0;
            self.audio_master = v(nfs4_assets::savedata::offset::RACE_MUSIC_VOLUME);
            self.audio_engine_scale = v(nfs4_assets::savedata::offset::ENGINE_VOLUME);
            self.audio_sfx_scale = v(nfs4_assets::savedata::offset::SOUND_FX_VOLUME);
            self.audio_speech_scale = v(nfs4_assets::savedata::offset::SPEECH_VOLUME);
        }
        self.lens_flare = self
            .config_dat
            .as_ref()
            .map(|c| c.get_u32(nfs4_assets::savedata::offset::LENS_FLARE) != 0)
            .unwrap_or(true);
        self.widescreen = self
            .config_dat
            .as_ref()
            .map(|c| c.get_u32(nfs4_assets::savedata::offset::WIDESCREEN) != 0)
            .unwrap_or(false);
        log::info!(
            "config.dat: fog={} tbuffer={} lensflare={}",
            self.config_dat
                .as_ref()
                .map(|c| c.get_u32(nfs4_assets::savedata::offset::FOG))
                .unwrap_or(0),
            self.config_dat
                .as_ref()
                .map(|c| c.get_u32(nfs4_assets::savedata::offset::TRIPLE_BUFFER))
                .unwrap_or(0),
            self.config_dat
                .as_ref()
                .map(|c| c.get_u32(nfs4_assets::savedata::offset::LENS_FLARE))
                .unwrap_or(0),
        );
        Ok(())
    }

    pub fn config_dat_bytes(&self) -> Option<Vec<u8>> {
        self.config_dat.as_ref().map(|c| c.normalized_for_save())
    }

    pub(crate) fn apply_slider(&mut self, link: &str, value: f32) {
        let stored = (value * 127.0).round() as u32;
        let offset = match link.to_ascii_uppercase().as_str() {
            "ASLD_MENUMUSIC" => Some(nfs4_assets::savedata::offset::MENU_MUSIC_VOLUME),
            "ASLD_RACEMUSIC" => Some(nfs4_assets::savedata::offset::RACE_MUSIC_VOLUME),
            "ASLD_SOUNDFX" => Some(nfs4_assets::savedata::offset::SOUND_FX_VOLUME),
            "ASLD_ENGINEVOLUME" => Some(nfs4_assets::savedata::offset::ENGINE_VOLUME),
            "ASLD_SPEECHVOLUME" => Some(nfs4_assets::savedata::offset::SPEECH_VOLUME),
            _ => None,
        };
        if let (Some(off), Some(cfg)) = (offset, self.config_dat.as_mut()) {
            cfg.set_u32(off, stored);
        }
        match link.to_ascii_uppercase().as_str() {
            "ASLD_ENGINEVOLUME" => {
                self.audio_engine_scale = value;
                log::info!("slider {link} = {:.0}%", value * 100.0);
            }
            "ASLD_SOUNDFX" => {
                self.audio_sfx_scale = value;
                log::info!("slider {link} = {:.0}%", value * 100.0);
            }
            "ASLD_MENUMUSIC" | "ASLD_RACEMUSIC" => {
                self.audio_master = value;
                if let Some(audio) = &self.audio {
                    if let Ok(mut st) = audio.lock() {
                        st.mixer.master_gain = value;
                    }
                }
                log::info!("slider {link} = {:.0}%", value * 100.0);
            }
            "ASLD_SPEECHVOLUME" => {
                self.audio_speech_scale = value;
                log::info!("slider {link} = {:.0}%", value * 100.0);
            }
            other => log::info!("slider {other} = {:.0}% (not wired)", value * 100.0),
        }
    }

    /// Current player-facing settings changed through menus.
    /// Authoritative audio clock (frames rendered by the mixer).
    pub fn audio_frame_clock(&self) -> Option<u64> {
        self.audio
            .as_ref()
            .and_then(|a| a.lock().ok().map(|st| st.mixer.frame_clock))
    }

    pub fn quit_requested(&self) -> bool {
        self.quit_requested
    }

    /// Restart the current race (Race Again).
    pub fn restart_race(&mut self) -> Result<()> {
        self.race = RaceState::default();
        // sub_51B890 (race setup) resets dword_853B5C (sim_tick) to 0 and sets
        // start_tick = 512. Mirror the reset here so a restarted race has a
        // tick origin like retail's (the tick is still not shown in the HUD).
        self.sim_clock = crate::timing::FixedTick64::new();
        self.skid_marks.clear();
        self.last_player_s = 0.0;
        if let (Some(data), Some(car)) = (self.track_data.clone(), self.car_name.clone()) {
            self.spawn_car_at_start(&data, &car)?;
        }
        self.close_menu();
        Ok(())
    }

    pub fn close_menu(&mut self) {
        self.menu_page = None;
        self.menu_lines.clear();
    }

    pub fn menu_settings(&self) -> (bool, bool, bool) {
        (self.fog_enabled, self.show_hud, self.show_opponent_list)
    }

    /// Load a `ghost.gst` replay and place the virtual car from its keyframes.
    pub fn load_ghost(&mut self, data: &[u8]) -> Result<()> {
        let keys = nfs4_assets::savedata::parse_ghost(data)?;
        if let Some(sp) = &self.spline {
            self.ghost_vroad = sp.pts.clone();
        }
        if self.ghost_vroad.is_empty() {
            anyhow::bail!("ghost: track not loaded");
        }
        log::info!("ghost: {} keyframes", keys.len());
        self.ghost_keys = keys;
        self.ghost_active = true;
        self.ghost_t = 0.0;
        self.race.countdown = 0.0;
        self.race.go_timer = 0.0;
        Ok(())
    }

    /// Camera preset index (0 chase, 1 bumper, 2 low, 3 heli, ...).
    pub fn set_camera_mode(&mut self, mode: u32) {
        self.camera_mode = mode;
    }

    pub fn set_ghost_playback(&mut self, on: bool) {
        self.ghost_active = on;
    }

    pub(crate) fn ghost_sample(&self) -> Option<(glam::Vec3, f32, f32)> {
        let keys = &self.ghost_keys;
        if keys.is_empty() || self.ghost_vroad.is_empty() {
            return None;
        }
        let tick = (self.ghost_t * 60.0).max(0.0);
        let kf = tick / 8.0;
        let k = (kf as usize).min(keys.len() - 1);
        let k2 = (k + 1).min(keys.len() - 1);
        let frac = (kf - k as f32).clamp(0.0, 1.0);
        // Offsets are in the node's local frame (right / up / forward), which
        // matches the decompiled decoder and keeps the car inside the lane.
        let place = |key: nfs4_assets::savedata::GhostKey| -> glam::Vec3 {
            let (pos, right, fwd) = self
                .ghost_vroad
                .get(key.slice as usize)
                .copied()
                .unwrap_or((glam::Vec3::ZERO, glam::Vec3::X, glam::Vec3::Z));
            pos + right * key.offset[0] + glam::Vec3::Y * key.offset[1] + fwd * key.offset[2]
        };
        let pa = place(keys[k]);
        let pb = place(keys[k2]);
        let pos = pa.lerp(pb, frac);
        let (_, _, fwd) = self
            .ghost_vroad
            .get(keys[k].slice as usize)
            .copied()
            .unwrap_or((glam::Vec3::ZERO, glam::Vec3::X, glam::Vec3::Z));
        let cam_yaw = fwd.x.atan2(-fwd.z);
        let car_yaw = fwd.x.atan2(fwd.z);
        Some((pos, cam_yaw, car_yaw))
    }

    pub fn set_rival_spacing(&mut self, metres: f32) {
        self.rival_spacing = metres.max(5.0);
    }

    /// Place the rivals at fixed track positions instead of by spacing.
    pub fn set_rival_arcs(&mut self, arcs: Vec<f32>) {
        self.rival_arcs = arcs;
    }

    pub fn set_player_name(&mut self, name: &str) {
        self.player_name = name.to_string();
    }

    pub fn set_hide_opponents(&mut self, on: bool) {
        self.hide_opponents = on;
    }

    pub fn set_hide_car(&mut self, on: bool) {
        self.hide_car = on;
    }

    /// Tell the engine the retail `CameraPose.kind` behind the current
    /// countdown/grid camera (`sub_43CBA0`: 1 In Car, 2 Bumper, 3 Heli,
    /// 4 Roof, 5 High, 6 Low).  In-car/bumper kinds sit on the player's car,
    /// so the countdown frame hides the own car.  Exterior chase kinds
    /// (3..=6) look at the car and therefore draw it during the countdown.
    /// Without a kind the legacy Bumper behaviour is kept (R505/R720).
    pub fn set_countdown_camera_kind(&mut self, kind: u32) {
        self.countdown_camera_kind = Some(kind);
    }

    /// Whether the current countdown camera kind hides the player's own car
    /// during the countdown (see [`Engine::set_countdown_camera_kind`]).
    pub fn countdown_hides_own_car(&self) -> bool {
        crate::camera::camera_kind_hides_own_car(self.countdown_camera_kind)
    }

    pub fn set_selftest_mode(&mut self, on: bool) {
        self.selftest_mode = on;
    }

    /// Start the race immediately (static reference shots skip the countdown).
    pub fn skip_countdown(&mut self) {
        self.race.countdown = 0.0;
        self.race.go_timer = 0.0;
    }

    /// Debug: set the remaining race-start countdown (seconds) so a screenshot
    /// can be taken at a specific dump-frame countdown light phase.
    pub fn set_countdown_remaining(&mut self, secs: f32) {
        self.race.countdown = secs.max(0.0);
    }

    pub fn set_widescreen(&mut self, on: bool) {
        self.widescreen = on;
    }

    /// Round 665: captured HUD canvas width (retail `dword_853A98` at the
    /// moment `sub_4DDF90` derives the marker size globals).  Default 3840
    /// keeps the journal1455 snapshot (60/84 px); the tick451 v4 oracle
    /// (45/63 px) implies 2880 = 2160*4/3.
    pub fn set_hud_canvas_width(&mut self, width: f32) {
        if width.is_finite() && width > 0.0 {
            self.hud_canvas_width = width;
        }
    }

    /// Round669: captured minimap view mode (retail HUD slot 0 `+0x4C` dword
    /// +19, the `a3` argument of `sub_4DDF90`).  0/1 = small panel (heading-up
    /// / north-up), 2/3 = full-screen (heading-up / north-up).  Only modes
    /// 1/3 change the generated geometry here (no node-heading rotation);
    /// the default 0 keeps the R505/journal1455 heading-up state.
    pub fn set_hud_map_mode(&mut self, mode: u32) {
        self.hud_map_mode = mode & 3;
    }

    /// Round666: install the HUD opponent list from per-racer state, following
    /// retail `sub_4CF010`: each entry is
    /// `(name, grid_slot (+0x1E8), rank (+0x2A4), colour)`.  Ranks 1..N are
    /// emitted leader-first; rank-0 (unranked) entries are appended last, as
    /// in the original second pass.  `None` (default) keeps the journal
    /// snapshot.  Eight entries are required (sub_4CF010 loops 1..=8).
    pub fn set_hud_opponent_state(&mut self, entries: &[(String, u32, u32, u32)]) {
        if entries.len() != 8 {
            return;
        }
        let rows = retail_hud_formula_data::opponent_rows_from_state(entries);
        if rows.len() == 8 {
            self.hud_opponent_rows = Some(rows);
            // Round727: the player racer is grid slot 0; its rank (+0x2A4) is
            // the POSITION value.  R725 tick640 still shows 8/8 with this
            // overlay data (the tide of the race has not changed); the old
            // live fallback recomputed it from rival progress and reported 1.
            if let Some(e) = entries.iter().find(|e| e.1 == 0) {
                if e.2 > 0 {
                    self.race.position = e.2;
                }
            }
        }
    }

    /// Round666: install an already rank-ordered `(name, colour)` list (unit
    /// tests / overlays that hold the post-`sub_4CF010` rows).
    pub fn set_hud_opponent_rows(&mut self, rows: Vec<(String, u32)>) {
        if rows.len() == 8 {
            self.hud_opponent_rows = Some(rows);
        }
    }

    /// Round666: drop the state-built opponent list (back to the snapshot).
    pub fn clear_hud_opponent_rows(&mut self) {
        self.hud_opponent_rows = None;
    }

    /// Round666: install the raw `dword_81A590[grid_slot]` palette used for
    /// the minimap marker tints (rows158..165, `sub_4DBB70`).
    pub fn set_hud_slot_palette(&mut self, palette: [u32; 8]) {
        self.hud_slot_palette = Some(palette);
    }

    /// Round729: captured `racer0+0x43C` speed input for `sub_4D3A70`'s
    /// speedometer needle rows 175/176 (see `sub_4D3950`).
    pub fn set_captured_hud_speed(&mut self, speed: f32) {
        self.captured_hud_speed = Some(speed);
    }

    /// Freeze the camera at a fixed pose (static reference screenshots).
    /// Place the camera at an arc along the track, looking forwards. Used to scan
    /// the whole circuit for a composition; the fixed poses in the configs then
    /// start from a measured point rather than a guess.
    pub fn camera_to_arc(&mut self, arc: f32) {
        if let Some(sp) = self.spline.clone() {
            let total = sp.total();
            let (p, _, f) = sp.sample(arc.rem_euclid(total));
            let yaw = f.x.atan2(-f.z);
            self.camera.position = p + glam::Vec3::Y * 1.2;
            self.camera.yaw = yaw;
            self.camera.pitch = 0.0;
            log::info!(
                "cam arc {arc:.1}: pos {:?} yaw {yaw:.4}",
                self.camera.position
            );
        }
    }
}
