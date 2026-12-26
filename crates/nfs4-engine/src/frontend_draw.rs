//! Engine-side half of the playable-demo front end: art cache, flow glue and
//! screen drawing. The pure state machine and catalogs live in
//! [`crate::frontend`].

use super::*;
use crate::frontend::{
    format_race_time, Frontend, FrontendEvent, FrontendKey, FrontendScreen, RaceRequest,
    RaceSummary, DIFFICULTIES, DIFFICULTY_RIVAL_BONUS, MAIN_MENU_ITEMS, PAUSE_ITEMS,
    RACE_TYPE_ITEMS, RESULT_ITEMS, SETUP_ROWS,
};

/// Front-end art textures, loaded lazily from the player's own installation.
#[derive(Default)]
pub(crate) struct FrontendArt {
    base_loaded: bool,
    title: Option<Texture>,
    main_bg: Option<Texture>,
    setup_bg: Option<Texture>,
    car_bg: Option<Texture>,
    /// The current car's six showcase slides (SL<dir>01..06.QFS).
    showcase: Vec<Texture>,
    showcase_dir: String,
    /// The current track's 640x480 slide (SLIDES/T{slide}_00.QFS).
    slide: Option<Texture>,
    slide_index: Option<usize>,
}

const C_WHITE: u32 = 0xFFFF_FFFF;
const C_YELLOW: u32 = 0xFFFF_D040;
const C_GREY: u32 = 0xFF8A_93A8;
const C_CYAN: u32 = 0xFF62_D8E8;
const C_DIM: u32 = 0xFF58_6278;

/// Bonus/pursuit cars reuse their base model's showcase slides where one
/// exists. Names are the `SL<dir>NN.QFS` stems; `None` means no slide set.
fn showcase_alias(dir: &str) -> Option<&'static str> {
    match dir {
        "B911" => Some("P911"),
        "BCAM" => Some("CCAM"),
        "PBMW" => Some("BMW5"),
        "PCAM" => Some("CCAM"),
        "PCOR" => Some("CCOR"),
        "PDIA" => Some("LDIA"),
        "PP91" => Some("P911"),
        _ => None,
    }
}

/// `DATA/FEART/TITLE_<letter>.QFS` letter for a TEXT language code.
pub(crate) fn title_language_letter(language: &str) -> &'static str {
    match language.trim().to_ascii_uppercase().as_str() {
        "FRE" => "F",
        "GER" => "G",
        "ITA" => "I",
        "SPA" => "S",
        "SWE" => "W",
        "UK" => "U",
        _ => "E",
    }
}

impl Engine {
    fn frontend_upload(
        &mut self,
        fsh: &nfs4_assets::fsh::FshArchive,
        wanted: &str,
    ) -> Option<Texture> {
        let image = fsh
            .images
            .iter()
            .flatten()
            .find(|i| i.name.eq_ignore_ascii_case(wanted))
            .or_else(|| fsh.images.iter().flatten().next())?;
        match self
            .thrash
            .alloc_texture(image.width, image.height, &image.rgba)
        {
            Ok(tex) => Some(tex),
            Err(e) => {
                log::warn!("frontend: texture upload failed ({wanted}): {e}");
                None
            }
        }
    }

    /// Title card, MMNU page backgrounds and the capsule-button atlas. Loaded
    /// once; failures leave `None` and the screens fall back to plain fills.
    fn ensure_frontend_base_art(&mut self) {
        if self.frontend_art.base_loaded {
            return;
        }
        self.frontend_art.base_loaded = true;
        let Some(data) = self.frontend_data.clone() else {
            return;
        };
        let title = format!(
            "DATA/FEART/TITLE_{}.QFS",
            title_language_letter(&self.menu_language)
        );
        if let Some(fsh) = crate::frontend::read_qfs_fsh(&data, &title) {
            self.frontend_art.title = self.frontend_upload(&fsh, "back");
        }
        if let Some(fsh) = crate::frontend::read_qfs_fsh(&data, "DATA/FEART/MMNU.QFS") {
            self.frontend_art.main_bg = self.frontend_upload(&fsh, "mmbg");
            self.frontend_art.setup_bg = self.frontend_upload(&fsh, "gnbg");
            self.frontend_art.car_bg = self.frontend_upload(&fsh, "cigb");
            for want in ["ib01", "ib02", "B_no", "B_hi"] {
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
        }
    }

    fn ensure_frontend_car_art(&mut self, dir: &str) {
        if self.frontend_art.showcase_dir == dir {
            return;
        }
        let Some(data) = self.frontend_data.clone() else {
            return;
        };
        for tex in self.frontend_art.showcase.drain(..) {
            self.thrash.free_texture(tex);
        }
        self.frontend_art.showcase_dir = dir.to_string();
        let mut alias = dir.to_string();
        let mut loaded = 0usize;
        for attempt in 0..2 {
            for i in 1..=6u32 {
                let archive = format!("DATA/SHOWCASE/ART/SL{alias}{i:02}.QFS");
                let Some(fsh) = crate::frontend::read_qfs_fsh(&data, &archive) else {
                    continue;
                };
                let Some(image) = fsh.images.iter().flatten().next() else {
                    continue;
                };
                match self
                    .thrash
                    .alloc_texture(image.width, image.height, &image.rgba)
                {
                    Ok(tex) => {
                        self.frontend_art.showcase.push(tex);
                        loaded += 1;
                    }
                    Err(e) => log::warn!("frontend: showcase upload failed: {e}"),
                }
            }
            if loaded > 0 || attempt == 1 {
                break;
            }
            match showcase_alias(dir) {
                Some(base) => alias = base.to_string(),
                None => break,
            }
        }
        log::debug!(
            "frontend: showcase {} -> {} slides",
            dir,
            self.frontend_art.showcase.len()
        );
    }

    fn ensure_frontend_track_art(&mut self, slide: usize) {
        if self.frontend_art.slide_index == Some(slide) && self.frontend_art.slide.is_some() {
            return;
        }
        let Some(data) = self.frontend_data.clone() else {
            return;
        };
        if let Some(old) = self.frontend_art.slide.take() {
            self.thrash.free_texture(old);
        }
        // The old texture is gone: never let its index satisfy the early-out
        // above if the new slide later fails to load.
        self.frontend_art.slide_index = None;
        let archive = format!("DATA/FEART/SLIDES/T{slide}_00.QFS");
        if let Some(fsh) = crate::frontend::read_qfs_fsh(&data, &archive) {
            self.frontend_art.slide = self.frontend_upload(&fsh, "back");
        }
        // Only cache the slide when its texture exists: a failed upload must
        // not permanently mask this slide (the next sync retries it).
        if self.frontend_art.slide.is_some() {
            self.frontend_art.slide_index = Some(slide);
        }
    }

    fn frontend_sync_art(&mut self) {
        let Some((screen, car_dir, slide)) = self.frontend.as_ref().map(|f| {
            (
                f.screen,
                f.car().map(|c| c.dir.clone()).unwrap_or_default(),
                f.track().map(|t| t.slide).unwrap_or(0),
            )
        }) else {
            return;
        };
        self.ensure_frontend_base_art();
        match screen {
            FrontendScreen::CarSelect | FrontendScreen::Setup => {
                self.ensure_frontend_car_art(&car_dir)
            }
            FrontendScreen::TrackSelect => self.ensure_frontend_track_art(slide),
            _ => {}
        }
    }

    /// Start the demo front end. Builds the catalogs from `data` and opens on
    /// the title card; the app then routes keys to `frontend_key`.
    pub fn begin_frontend(&mut self, data: &GameData, language: &str) -> Result<()> {
        let catalog = crate::frontend::FrontendCatalog::from_game(data, language);
        if catalog.cars.is_empty() || catalog.tracks.is_empty() {
            anyhow::bail!("frontend catalog is empty (no cars/tracks)");
        }
        log::info!(
            "frontend: {} cars, {} tracks (language {language})",
            catalog.cars.len(),
            catalog.tracks.len()
        );
        self.menu_language = language.trim().to_ascii_uppercase();
        // Menu text uses the same FFN font the race HUD loads with the track.
        // The front end opens before any track exists, so load it here.
        if self.hud.is_none() {
            let layout = self.hud_layout.clone();
            self.load_hud(data, &layout);
        }
        self.frontend = Some(Frontend::new(catalog));
        self.frontend_data = Some(data.clone());
        self.frontend_sync_art();
        if let Some(fe) = &self.frontend {
            log::info!("frontend: screen {}", fe.screen.name());
        }
        Ok(())
    }

    pub fn frontend_screen(&self) -> Option<FrontendScreen> {
        self.frontend.as_ref().map(|f| f.screen)
    }

    /// True while the front-end screen replaces the race frame.
    pub(crate) fn frontend_overlay_active(&self) -> bool {
        self.frontend
            .as_ref()
            .is_some_and(|f| f.screen.blocks_simulation())
    }

    /// Feed one front-end key. The app must handle `RaceRequested` and `Quit`.
    pub fn frontend_key(&mut self, key: FrontendKey) -> FrontendEvent {
        let Some(fe) = self.frontend.as_mut() else {
            return FrontendEvent::None;
        };
        let before = fe.screen;
        let event = fe.key(key);
        let after = fe.screen;
        if before != after {
            log::info!("frontend: {} -> {}", before.name(), after.name());
        }
        if let Some(fe) = self.frontend.as_ref() {
            if fe.message_t > 2.9 && !fe.message.is_empty() {
                log::info!("frontend: {}", fe.message);
            }
            if after == FrontendScreen::Results {
                if let Some(s) = &fe.summary {
                    log::info!(
                        "frontend: results position {}/{} total {} best {}",
                        s.position,
                        s.racers,
                        format_race_time(s.total_ticks),
                        s.best_ticks
                            .map(format_race_time)
                            .unwrap_or_else(|| "-".into())
                    );
                }
            }
        }
        self.frontend_sync_art();
        event
    }

    /// Load the requested grid for the demo. Blocks while the track is decoded
    /// (the app presents the Loading card first) and then resumes the normal
    /// race engine with the countdown running.
    pub fn start_frontend_race(&mut self, data: &GameData, request: &RaceRequest) -> Result<()> {
        // Race Again on the same circuit reuses the decoded track; only a new
        // location pays the multi-second load (and its textures) again.
        let same_track = self.track_data.is_some()
            && self.frontend_loaded_track.as_deref() == Some(request.track.as_str());
        if !same_track {
            self.load_track(data, &request.track)?;
            self.frontend_loaded_track = Some(request.track.clone());
        }
        self.race = RaceState::default();
        self.race.laps = request.laps.max(1);
        self.sim_clock = crate::timing::FixedTick64::new();
        self.last_player_s = 0.0;
        self.skid_marks.clear();
        self.rival_difficulty_bonus = DIFFICULTY_RIVAL_BONUS
            .get(request.difficulty as usize)
            .copied()
            .unwrap_or(0.0);
        self.spawn_car_at_start(data, &request.car)?;
        self.set_drive_mode(true);
        self.close_menu();
        if let Some(fe) = self.frontend.as_mut() {
            fe.begin_race(request.clone());
        }
        log::info!(
            "frontend: race {} / {} laps {} difficulty {}",
            request.car,
            request.track,
            request.laps,
            DIFFICULTIES
                .get(request.difficulty as usize)
                .copied()
                .unwrap_or("Normal")
        );
        Ok(())
    }

    /// Convert the finished race into the results screen.
    pub(crate) fn frontend_check_finish(&mut self) {
        let Some(fe) = self.frontend.as_ref() else {
            return;
        };
        if fe.screen != FrontendScreen::Racing || !self.race.finished {
            return;
        }
        let Some(sp) = self.spline.clone() else {
            return;
        };
        let player_s = self
            .car
            .as_ref()
            .map(|c| sp.arc[sp.nearest_index(c.pos)])
            .unwrap_or(0.0);
        let rival_progress: Vec<(u32, f32)> = self.rivals.iter().map(|r| (r.laps, r.s)).collect();
        let track = fe.track().map(|t| t.name.clone()).unwrap_or_default();
        let car = fe.car().map(|c| c.name.clone()).unwrap_or_default();
        let summary = RaceSummary::from_race(
            &self.race,
            &rival_progress,
            sp.total(),
            player_s,
            &track,
            &car,
        );
        if let Some(fe) = self.frontend.as_mut() {
            if fe.finish_race(summary) {
                log::info!("frontend: race finished -> results");
            }
        }
    }

    // -------------------------- drawing helpers --------------------------

    fn fq(
        &mut self,
        sx: f32,
        sy: f32,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        uv: [f32; 4],
        color: u32,
    ) -> Result<()> {
        self.thrash
            .draw_quad(x * sx, y * sy, w * sx, h * sy, uv, color, [1.0; 4])
    }

    fn fbg(&mut self, tex: Option<Texture>, w: f32, h: f32) -> Result<()> {
        self.thrash.set_point_filter(false);
        self.thrash.set_texture(tex);
        self.thrash.draw_quad(
            0.0,
            0.0,
            w,
            h,
            [0.0, 0.0, 1.0, 1.0],
            if tex.is_some() {
                0xFFFF_FFFF
            } else {
                0xFF0A_1220
            },
            [1.0; 4],
        )
    }

    /// One capsule-selection row (retail MMNU `ib01`/`ib02` bar + arrow cap).
    fn fbar(&mut self, sx: f32, sy: f32, x: f32, y: f32, w: f32, selected: bool) -> Result<()> {
        let bar = if selected { "ib02" } else { "ib01" };
        self.thrash.set_point_filter(false);
        if let Some(tex) = self.menu_atlas.get(bar).copied() {
            self.thrash.set_texture(Some(tex));
            self.fq(
                sx,
                sy,
                x,
                y - 3.0,
                w,
                18.0,
                [0.0, 0.0, 1.0, 1.0],
                0xFFFF_FFFF,
            )?;
            let cap = if selected { "B_hi" } else { "B_no" };
            if let Some(ctex) = self.menu_atlas.get(cap).copied() {
                self.thrash.set_texture(Some(ctex));
                self.fq(
                    sx,
                    sy,
                    x + 4.0,
                    y + 0.5,
                    10.0,
                    12.0,
                    [0.0, 0.0, 1.0, 1.0],
                    0xFFFF_FFFF,
                )?;
            }
        } else {
            self.thrash.set_texture(None);
            self.fq(
                sx,
                sy,
                x,
                y - 3.0,
                w,
                18.0,
                [0.0; 4],
                if selected { 0xFF24_3B6B } else { 0xFF10_192A },
            )?;
        }
        Ok(())
    }

    fn ftext(
        &mut self,
        sx: f32,
        sy: f32,
        text: &str,
        x: f32,
        y: f32,
        scale: f32,
        color: u32,
    ) -> Result<()> {
        self.draw_text(text, x * sx, y * sy, scale * sy, color)
    }

    fn ftext_c(
        &mut self,
        sx: f32,
        sy: f32,
        text: &str,
        cx: f32,
        y: f32,
        scale: f32,
        color: u32,
    ) -> Result<()> {
        let sc = scale * sy;
        let tw = self.text_width(text, sc);
        self.draw_text(text, cx * sx - tw * 0.5, y * sy, sc, color)
    }

    fn ftext_r(
        &mut self,
        sx: f32,
        sy: f32,
        text: &str,
        rx: f32,
        y: f32,
        scale: f32,
        color: u32,
    ) -> Result<()> {
        let sc = scale * sy;
        let tw = self.text_width(text, sc);
        self.draw_text(text, rx * sx - tw, y * sy, sc, color)
    }

    fn fpanel(
        &mut self,
        sx: f32,
        sy: f32,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        fill: u32,
    ) -> Result<()> {
        self.thrash.set_texture(None);
        self.fq(sx, sy, x, y, w, h, [0.0; 4], fill)?;
        let edge = 0xFF2E_4C8A;
        self.fq(sx, sy, x, y, w, 1.5, [0.0; 4], edge)?;
        self.fq(sx, sy, x, y + h - 1.5, w, 1.5, [0.0; 4], edge)?;
        self.fq(sx, sy, x, y, 1.5, h, [0.0; 4], edge)?;
        self.fq(sx, sy, x + w - 1.5, y, 1.5, h, [0.0; 4], edge)?;
        Ok(())
    }

    fn fhint(&mut self, sx: f32, sy: f32, text: &str) -> Result<()> {
        self.ftext_c(sx, sy, text, 320.0, 458.0, 0.55, C_DIM)
    }

    fn frontend_message(&mut self, sx: f32, sy: f32, message: &str, y: f32) -> Result<()> {
        if message.is_empty() {
            return Ok(());
        }
        // Small dark strip so the notice stays readable over any background.
        let sc = 0.72 * sy;
        let tw = self.text_width(message, sc);
        let cx = 320.0 * sx;
        self.thrash.set_texture(None);
        self.thrash.draw_quad(
            cx - tw * 0.5 - 10.0,
            y * sy - 3.0,
            tw + 20.0,
            sc + 6.0,
            [0.0; 4],
            0xC000_0000,
            [1.0; 4],
        )?;
        self.draw_text(message, cx - tw * 0.5, y * sy, sc, C_CYAN)
    }

    /// Draw the current front-end screen on the 640x480 logical canvas that
    /// `w` x `h` pixels represent. Called instead of the race scene.
    pub(crate) fn draw_frontend(&mut self, w: f32, h: f32) -> Result<()> {
        // The screen helpers take `&mut self`, so move the front-end state out
        // for the duration of the draw (and put it back even on error). This
        // avoids cloning the whole catalog (22 cars of feed strings) per frame.
        let Some(fe) = self.frontend.take() else {
            return Ok(());
        };
        let result = self.draw_frontend_frame(w, h, &fe);
        self.frontend = Some(fe);
        result
    }

    fn draw_frontend_frame(&mut self, w: f32, h: f32, fe: &Frontend) -> Result<()> {
        let sx = w / 640.0;
        let sy = h / 480.0;
        self.thrash.state.depth_test = false;
        self.thrash.set_point_filter(false);
        self.thrash.set_texture(None);
        match fe.screen {
            FrontendScreen::Title => self.draw_frontend_title(sx, sy, fe)?,
            FrontendScreen::Main => self.draw_frontend_main(sx, sy, fe)?,
            FrontendScreen::RaceType => self.draw_frontend_race_type(sx, sy, fe)?,
            FrontendScreen::Setup => self.draw_frontend_setup(sx, sy, fe)?,
            FrontendScreen::CarSelect => self.draw_frontend_car_select(sx, sy, fe)?,
            FrontendScreen::TrackSelect => self.draw_frontend_track_select(sx, sy, fe)?,
            FrontendScreen::Loading => self.draw_frontend_loading(sx, sy, fe)?,
            FrontendScreen::Paused => self.draw_frontend_paused(sx, sy, fe)?,
            FrontendScreen::Results => self.draw_frontend_results(sx, sy, fe)?,
            FrontendScreen::Racing => {}
        }
        self.thrash.set_texture(None);
        self.thrash.state.depth_test = true;
        Ok(())
    }

    fn draw_frontend_title(&mut self, sx: f32, sy: f32, fe: &Frontend) -> Result<()> {
        let title = self.frontend_art.title;
        self.fbg(title, 640.0 * sx, 480.0 * sy)?;
        // Fade in from black.
        let fade = (fe.title_t / 0.8).clamp(0.0, 1.0);
        if fade < 1.0 {
            let alpha = ((1.0 - fade) * 255.0) as u32;
            self.thrash.set_texture(None);
            self.fq(sx, sy, 0.0, 0.0, 640.0, 480.0, [0.0; 4], alpha << 24)?;
        }
        // The title artwork doubles as the loading card and carries the
        // retail "LOADING" line; cover that band and show our own prompt.
        self.thrash.set_texture(None);
        self.fq(sx, sy, 0.0, 368.0, 640.0, 96.0, [0.0; 4], 0xFF06_0C18)?;
        if fe.title_t >= 0.8 {
            let blink = (fe.title_t * 2.0) as u32 % 2 == 0;
            if blink {
                self.ftext_c(sx, sy, "PRESS ENTER", 320.0, 390.0, 1.05, C_YELLOW)?;
            }
            self.ftext_c(
                sx,
                sy,
                "PRESS ANY KEY TO CONTINUE",
                320.0,
                426.0,
                0.6,
                C_GREY,
            )?;
        }
        Ok(())
    }

    fn draw_frontend_logo(&mut self, sx: f32, sy: f32) -> Result<()> {
        // Crop the NFS logo band out of the title artwork (rows 128..262).
        if let Some(title) = self.frontend_art.title {
            self.thrash.set_point_filter(false);
            self.thrash.set_texture(Some(title));
            let uv = [40.0 / 640.0, 128.0 / 480.0, 600.0 / 640.0, 262.0 / 480.0];
            self.fq(
                sx,
                sy,
                12.0,
                34.0,
                224.0,
                224.0 * (134.0 / 560.0),
                uv,
                0xFFFF_FFFF,
            )?;
        }
        self.ftext(
            sx,
            sy,
            "A PLAYABLE RECONSTRUCTION",
            20.0,
            98.0,
            0.56,
            C_CYAN,
        )?;
        self.ftext(sx, sy, "NFS4 4.50 ASSETS  /  DEMO", 20.0, 112.0, 0.5, C_DIM)?;
        Ok(())
    }

    fn draw_frontend_main(&mut self, sx: f32, sy: f32, fe: &Frontend) -> Result<()> {
        let bg = self.frontend_art.main_bg;
        self.fbg(bg, 640.0 * sx, 480.0 * sy)?;
        self.draw_frontend_logo(sx, sy)?;
        self.ftext_c(sx, sy, "MAIN MENU", 438.0, 64.0, 1.0, C_YELLOW)?;
        for (i, (label, enabled)) in MAIN_MENU_ITEMS.iter().enumerate() {
            let y = 100.0 + i as f32 * 33.0;
            let selected = i == fe.cursor;
            self.fbar(sx, sy, 282.0, y, 330.0, selected)?;
            let color = if selected {
                if *enabled {
                    C_YELLOW
                } else {
                    0xFFB0_A468
                }
            } else if *enabled {
                C_WHITE
            } else {
                C_DIM
            };
            self.ftext(sx, sy, label, 306.0, y, 0.92, color)?;
        }
        self.ftext_c(
            sx,
            sy,
            "UP / DOWN  SELECT      ENTER  CONFIRM",
            320.0,
            360.0,
            0.55,
            C_DIM,
        )?;
        self.frontend_message(sx, sy, &fe.message, 392.0)?;
        self.fhint(
            sx,
            sy,
            "SINGLE PLAYER ARCADE: RACE TYPE -> CAR / TRACK -> GRID  |  ESC: BACK",
        )?;
        Ok(())
    }

    fn draw_frontend_race_type(&mut self, sx: f32, sy: f32, fe: &Frontend) -> Result<()> {
        let bg = self.frontend_art.main_bg;
        self.fbg(bg, 640.0 * sx, 480.0 * sy)?;
        self.frontend_overlay(sx, sy, 0xA000_0000)?;
        self.fpanel(sx, sy, 170.0, 162.0, 300.0, 254.0, 0xE610_1828)?;
        self.ftext_c(sx, sy, "Select race type:", 320.0, 180.0, 0.86, C_YELLOW)?;
        for (i, (label, enabled)) in RACE_TYPE_ITEMS.iter().enumerate() {
            let y = 224.0 + i as f32 * 31.0;
            let selected = i == fe.cursor;
            self.fbar(sx, sy, 204.0, y, 232.0, selected)?;
            let color = if selected && *enabled {
                C_YELLOW
            } else if *enabled {
                C_WHITE
            } else {
                C_DIM
            };
            self.ftext(sx, sy, label, 228.0, y, 0.88, color)?;
        }
        self.frontend_message(sx, sy, &fe.message, 432.0)?;
        self.fhint(
            sx,
            sy,
            "UP / DOWN  SELECT      ENTER  CONFIRM      ESC  BACK",
        )?;
        Ok(())
    }

    fn draw_frontend_setup(&mut self, sx: f32, sy: f32, fe: &Frontend) -> Result<()> {
        let bg = self.frontend_art.setup_bg;
        self.fbg(bg, 640.0 * sx, 480.0 * sy)?;
        self.ftext_c(sx, sy, "SINGLE RACE", 320.0, 26.0, 1.28, C_YELLOW)?;
        for (i, label) in SETUP_ROWS.iter().enumerate() {
            let y = 96.0 + i as f32 * 44.0;
            let selected = i == fe.cursor;
            self.fbar(sx, sy, 48.0, y, 344.0, selected)?;
            let label_color = if selected { C_YELLOW } else { C_WHITE };
            self.ftext(sx, sy, label, 72.0, y, 0.92, label_color)?;
            let value = fe.setup_value(i);
            if !value.is_empty() {
                let vc = if selected { 0xFFFF_E070 } else { C_WHITE };
                self.ftext(sx, sy, &value, 410.0, y, 0.86, vc)?;
            }
        }
        // Selected car's fedata spec line gives the setup page some substance.
        let summary = fe.setup_car_summary();
        if !summary.is_empty() {
            self.ftext(sx, sy, &summary, 54.0, 372.0, 0.6, C_GREY)?;
        }
        self.ftext_c(
            sx,
            sy,
            "LEFT / RIGHT  CHANGE      ENTER  OPEN / CONFIRM      ESC  BACK",
            320.0,
            398.0,
            0.52,
            C_DIM,
        )?;
        self.frontend_message(sx, sy, &fe.message, 420.0)?;
        self.fhint(
            sx,
            sy,
            "PLAYER CAR / LOCATION OPEN THE SHOWCASE AND TRACK SLIDES",
        )?;
        Ok(())
    }

    fn draw_frontend_car_select(&mut self, sx: f32, sy: f32, fe: &Frontend) -> Result<()> {
        let bg = self.frontend_art.car_bg;
        self.fbg(bg, 640.0 * sx, 480.0 * sy)?;
        self.frontend_overlay(sx, sy, 0xA800_0000)?;
        let count = fe.catalog.cars.len();
        let Some(car) = fe.car() else {
            return Ok(());
        };
        self.ftext(sx, sy, "SELECT CAR", 22.0, 16.0, 1.08, C_YELLOW)?;
        self.ftext_r(
            sx,
            sy,
            &format!("{:02} / {:02}", fe.car_index + 1, count),
            620.0,
            22.0,
            0.66,
            C_GREY,
        )?;

        // Showcase slideshow (retail SLLDIA01..06 style artwork).
        let (px, py, pw, ph) = (20.0, 52.0, 384.0, 244.0);
        let slides = self.frontend_art.showcase.len();
        if slides > 0 {
            let frame = ((fe.carousel_t / 0.8) as usize) % slides;
            let tex = self.frontend_art.showcase[frame];
            self.thrash.set_point_filter(false);
            self.thrash.set_texture(Some(tex));
            self.fq(sx, sy, px, py, pw, ph, [0.0, 0.0, 1.0, 1.0], 0xFFFF_FFFF)?;
            let dots_x = px + 10.0;
            let dots_y = py + ph + 8.0;
            for i in 0..slides {
                self.thrash.set_texture(None);
                self.fq(
                    sx,
                    sy,
                    dots_x + i as f32 * 12.0,
                    dots_y,
                    7.0,
                    4.0,
                    [0.0; 4],
                    if i == frame { C_YELLOW } else { 0xFF33_4258 },
                )?;
            }
        } else {
            self.fpanel(sx, sy, px, py, pw, ph, 0xFF0B_1424)?;
            self.ftext_c(
                sx,
                sy,
                &car.name,
                px + pw * 0.5,
                py + ph * 0.5 - 8.0,
                0.9,
                C_GREY,
            )?;
        }

        // Info panel (fedata.<LANG> spec sheet of this car).
        let ix = 420.0;
        self.ftext(sx, sy, &car.name, ix, 54.0, 0.82, C_YELLOW)?;
        if !car.fedata.manufacturer.is_empty() || !car.fedata.model.is_empty() {
            let sub = format!("{}  {}", car.fedata.manufacturer, car.fedata.model);
            self.ftext(sx, sy, &sub, ix, 78.0, 0.62, C_GREY)?;
        }
        let f = &car.fedata;
        let specs: [(&str, &str); 6] = [
            ("Power", &f.power),
            ("Top speed", &f.top_speed),
            ("0-60 mph", &f.zero_to_sixty),
            ("Weight", &f.weight),
            ("Engine", &f.engine),
            ("Price", &f.price),
        ];
        if f.has_specs {
            for (i, (label, value)) in specs.iter().enumerate() {
                let y = 106.0 + i as f32 * 22.0;
                self.ftext(sx, sy, label, ix, y, 0.58, C_CYAN)?;
                let shown = if value.trim().is_empty() {
                    "n/a"
                } else {
                    value.trim()
                };
                self.ftext(sx, sy, shown, ix + 78.0, y, 0.58, C_WHITE)?;
            }
        } else {
            self.ftext(
                sx,
                sy,
                "No spec sheet in the retail",
                ix,
                106.0,
                0.62,
                C_GREY,
            )?;
            self.ftext(sx, sy, "data for this car; it only", ix, 126.0, 0.55, C_DIM)?;
            self.ftext(
                sx,
                sy,
                "carries a name / paint list.",
                ix,
                140.0,
                0.55,
                C_DIM,
            )?;
        }
        self.ftext_c(
            sx,
            sy,
            "LEFT / RIGHT  BROWSE      ENTER  CONFIRM      ESC  BACK",
            320.0,
            448.0,
            0.56,
            C_DIM,
        )?;
        Ok(())
    }

    fn draw_frontend_track_select(&mut self, sx: f32, sy: f32, fe: &Frontend) -> Result<()> {
        let slide_tex = self.frontend_art.slide;
        self.fbg(slide_tex, 640.0 * sx, 480.0 * sy)?;
        let count = fe.catalog.tracks.len();
        self.thrash.set_texture(None);
        self.fq(sx, sy, 0.0, 0.0, 640.0, 26.0, [0.0; 4], 0x9000_0000)?;
        self.ftext(sx, sy, "LOCATION", 18.0, 2.0, 0.66, C_YELLOW)?;
        self.ftext_r(
            sx,
            sy,
            &format!("{:02} / {:02}", fe.track_index + 1, count),
            620.0,
            3.0,
            0.58,
            C_WHITE,
        )?;
        self.thrash.set_texture(None);
        self.fq(sx, sy, 0.0, 432.0, 640.0, 48.0, [0.0; 4], 0xC000_0000)?;
        let name = fe.track().map(|t| t.name.clone()).unwrap_or_default();
        self.ftext_c(sx, sy, &name, 320.0, 440.0, 0.7, C_WHITE)?;
        self.ftext_c(
            sx,
            sy,
            "LEFT / RIGHT  BROWSE      ENTER  CONFIRM      ESC  BACK",
            320.0,
            464.0,
            0.5,
            C_DIM,
        )?;
        Ok(())
    }

    fn draw_frontend_loading(&mut self, sx: f32, sy: f32, fe: &Frontend) -> Result<()> {
        let title = self.frontend_art.title;
        self.fbg(title, 640.0 * sx, 480.0 * sy)?;
        self.frontend_overlay(sx, sy, 0x6000_0000)?;
        self.thrash.set_texture(None);
        self.fq(sx, sy, 0.0, 424.0, 640.0, 56.0, [0.0; 4], 0xE000_0000)?;
        let track = fe.track().map(|t| t.name.clone()).unwrap_or_default();
        let car = fe.car().map(|c| c.name.clone()).unwrap_or_default();
        self.ftext_c(
            sx,
            sy,
            &format!("{track}  /  {car}"),
            320.0,
            432.0,
            0.66,
            C_YELLOW,
        )?;
        self.ftext_c(
            sx,
            sy,
            "PREPARING THE START GRID ...",
            320.0,
            452.0,
            0.56,
            C_GREY,
        )?;
        Ok(())
    }

    fn draw_frontend_paused(&mut self, sx: f32, sy: f32, fe: &Frontend) -> Result<()> {
        let bg = self.frontend_art.main_bg;
        self.fbg(bg, 640.0 * sx, 480.0 * sy)?;
        self.frontend_overlay(sx, sy, 0xB000_0000)?;
        self.ftext_c(sx, sy, "GAME PAUSED", 320.0, 128.0, 1.5, C_YELLOW)?;
        for (i, label) in PAUSE_ITEMS.iter().enumerate() {
            let y = 216.0 + i as f32 * 46.0;
            let selected = i == fe.cursor;
            self.fbar(sx, sy, 196.0, y, 252.0, selected)?;
            self.ftext(
                sx,
                sy,
                label,
                220.0,
                y,
                0.9,
                if selected { C_YELLOW } else { C_WHITE },
            )?;
        }
        self.frontend_message(sx, sy, &fe.message, 404.0)?;
        self.fhint(
            sx,
            sy,
            "UP / DOWN  SELECT      ENTER  CONFIRM      ESC  CONTINUE",
        )?;
        Ok(())
    }

    fn draw_frontend_results(&mut self, sx: f32, sy: f32, fe: &Frontend) -> Result<()> {
        let bg = self.frontend_art.main_bg;
        self.fbg(bg, 640.0 * sx, 480.0 * sy)?;
        self.frontend_overlay(sx, sy, 0xB000_0000)?;
        self.ftext_c(sx, sy, "RACE COMPLETE", 320.0, 22.0, 1.35, C_YELLOW)?;
        if let Some(s) = &fe.summary {
            self.ftext_c(
                sx,
                sy,
                &format!("POSITION   {} / {}", s.position, s.racers),
                320.0,
                74.0,
                1.0,
                C_WHITE,
            )?;
            self.ftext_c(
                sx,
                sy,
                &format!("TOTAL TIME   {}", format_race_time(s.total_ticks)),
                320.0,
                102.0,
                0.85,
                C_WHITE,
            )?;
            self.ftext_c(
                sx,
                sy,
                &format!(
                    "BEST LAP   {}",
                    s.best_ticks
                        .map(format_race_time)
                        .unwrap_or_else(|| "-".into())
                ),
                320.0,
                124.0,
                0.85,
                C_WHITE,
            )?;
            self.ftext_c(
                sx,
                sy,
                &format!("{}  /  {}", s.track, s.car),
                320.0,
                148.0,
                0.62,
                C_GREY,
            )?;
            for (i, ticks) in s.lap_ticks.iter().take(8).enumerate() {
                let col = i / 4;
                let row = i % 4;
                let x = 148.0 + col as f32 * 250.0;
                let y = 180.0 + row as f32 * 19.0;
                let text = format!("LAP {}   {}", i + 1, format_race_time(*ticks));
                self.ftext(sx, sy, &text, x, y, 0.66, C_CYAN)?;
            }
        }
        for (i, label) in RESULT_ITEMS.iter().enumerate() {
            let y = 294.0 + i as f32 * 34.0;
            let selected = i == fe.cursor;
            self.fbar(sx, sy, 206.0, y, 256.0, selected)?;
            self.ftext(
                sx,
                sy,
                label,
                230.0,
                y,
                0.88,
                if selected { C_YELLOW } else { C_WHITE },
            )?;
        }
        self.fhint(
            sx,
            sy,
            "UP / DOWN  SELECT      ENTER  CONFIRM      ESC  MAIN MENU",
        )?;
        Ok(())
    }

    fn frontend_overlay(&mut self, sx: f32, sy: f32, color: u32) -> Result<()> {
        self.thrash.set_texture(None);
        self.fq(sx, sy, 0.0, 0.0, 640.0, 480.0, [0.0; 4], color)
    }
}
