use super::*;

impl Engine {
    /// Screen-space origin of the 4:3 logical viewport (letterbox offset).
    pub fn logical_offset(&self) -> (u32, u32) {
        self.logical_offset
    }

    /// Select the HUD layout (`render.hud_layout` in `nfs4.yaml`).
    pub fn set_menu_language(&mut self, language: impl Into<String>) {
        self.menu_language = language.into();
        self.texts = None;
    }

    pub fn set_hud_layout(&mut self, layout: impl Into<String>) {
        self.hud_layout = layout.into();
    }

    /// Toggle the environment layers (YAML `render.sky` / `render.fog`).
    /// Fog falloff mode and exponential density (YAML `render.fog_mode`).
    /// Multiply the track's sun intensity (overcast look for the references).
    /// Shift the TIME panel horizontally (fraction of frame width).
    /// Use the 16:9 capture-measured HUD rects.
    pub fn set_hud_16x9(&mut self, on: bool) {
        self.hud_16x9 = on;
    }

    pub fn set_hud_time_dx(&mut self, dx: f32) {
        self.hud_time_dx = dx;
    }

    pub fn set_sun_scale(&mut self, scale: f32) {
        self.sun_scale = scale.max(0.0);
    }

    /// Per-material texture gain from YAML (`render.tex_gain_map`).
    pub fn set_tex_gain_map(&mut self, spec: Option<String>) {
        self.tex_gain_map = spec;
    }

    pub fn set_fog(&mut self, mode: crate::scene::FogMode, density: f32) {
        self.fog_mode = mode;
        self.fog_density = density.max(0.0);
    }

    /// Override the linear fog range (metres). `end = 0` keeps the track default.
    pub fn set_fog_range(&mut self, start: f32, end: f32) {
        self.fog_start = start.max(0.0);
        self.fog_end = end.max(0.0);
    }

    /// Share the audio state with the engine so car sounds can be driven.
    /// Decode `DATA/AUDIO/MUSIC/<name>.ASF` and loop it in the background.
    pub fn start_music(&mut self, data: &GameData, name: &str) -> Result<()> {
        let Some(state) = self.audio.clone() else {
            return Ok(());
        };
        let bytes = data.read(&format!("DATA/AUDIO/MUSIC/{name}.ASF"))?;
        let stream = nfs4_assets::audio::parse_asf(&bytes)?;
        let (pcm, channels, rate) = stream.decode()?;
        let sample = nfs4_audio::bank::pcm_to_sample(&pcm, channels, rate, self.audio_rate, 0, 0)
            .map_err(|e| anyhow::anyhow!("music: {e}"))?;
        if let Ok(mut guard) = state.lock() {
            guard.add_clip("music", std::sync::Arc::new(sample));
            self.music_voice = guard.play_looping("music", 0.35, 0.0);
        }
        log::info!("music: {name}.ASF loop started");
        Ok(())
    }

    pub fn set_audio_rate(&mut self, rate: u32) {
        self.audio_rate = rate;
    }

    pub fn attach_audio(
        &mut self,
        state: std::sync::Arc<std::sync::Mutex<nfs4_audio::device::AudioState>>,
    ) {
        if let Ok(mut st) = state.lock() {
            st.mixer.master_gain = self.audio_master;
        }
        self.audio = Some(state);
    }

    /// Load `careng.bnk` from the car VIV and start the engine loop.
    pub(crate) fn start_engine_sound(&mut self, data: &GameData, car: &str) -> Result<()> {
        let Some(state) = self.audio.clone() else {
            return Ok(());
        };
        // A restart replaces the engine/skid loops. Stop (not just forget) the
        // previous race's voice ids first: a looping voice stays in the mixer
        // until stopped, so clearing the id list alone would layer every old
        // engine over the new one.
        {
            let mut guard = state
                .lock()
                .map_err(|_| anyhow::anyhow!("audio state poisoned"))?;
            for id in self.engine_voices.drain(..) {
                guard.mixer.stop_voice(id);
            }
            if let Some(id) = self.skid_voice.take() {
                guard.mixer.stop_voice(id);
            }
            self.engine_slots = 0;
        }
        let bank_bytes =
            data.read_archive_member(&format!("DATA/CARS/{car}/CAR.VIV"), "careng.bnk")?;
        let bank = nfs4_audio::bank::load_bnk(&bank_bytes, 48_000)
            .map_err(|e| anyhow::anyhow!("careng.bnk: {e}"))?;
        let mut guard = state
            .lock()
            .map_err(|_| anyhow::anyhow!("audio state poisoned"))?;
        let slot_ids = bank.filled_slot_ids();
        log::info!("engine bank slot ids: {slot_ids:?}");
        let mut slots = 0usize;
        for (i, slot) in slot_ids.iter().enumerate() {
            let Some(clip) = bank.clips.get(*slot).and_then(|v| v.first()) else {
                continue;
            };
            let name = format!("eng{i}");
            guard.add_clip(name.clone(), clip.sample.clone());
            if let Some(id) = guard.play_looping(&name, 0.0, 0.0) {
                self.engine_voices.push(id);
                slots += 1;
            }
        }
        self.engine_slots = slots;
        log::info!(
            "engine sound: {} bank slots, {} voices",
            bank.filled_slots(),
            slots
        );

        // SFX: skid loop (SCRATE slot 0) and impact one-shot (GEN slot 5).
        if let Ok(bytes) = data.read("DATA/AUDIO/SFX/SCRATE.BNK") {
            if let Ok(bank) = nfs4_audio::bank::load_bnk(&bytes, 48_000) {
                if let Some(clip) = bank.clips.first().and_then(|v| v.first()) {
                    guard.add_clip("skid", clip.sample.clone());
                    self.skid_voice = guard.play_looping("skid", 0.0, 0.0);
                }
            }
        }
        if let Ok(bytes) = data.read("DATA/AUDIO/SFX/GEN.BNK") {
            if let Ok(bank) = nfs4_audio::bank::load_bnk(&bytes, 48_000) {
                if let Some(clip) = bank.clips.get(5).and_then(|v| v.first()) {
                    guard.add_clip("impact", clip.sample.clone());
                }
            }
        }
        Ok(())
    }
}
