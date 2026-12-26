use super::*;

impl Engine {

    pub fn set_foliage_alpha_ref(&mut self, value: f32) {
        self.foliage_alpha_ref = value.clamp(0.0, 1.0);
    }

    pub fn set_billboards(&mut self, on: bool) {
        self.billboards_enabled = on;
    }

    pub fn set_lighting(&mut self, on: bool) {
        self.lighting_enabled = on;
    }

    pub fn set_gpu_fog(&mut self, on: bool) {
        self.gpu_fog = on;
    }

    pub fn set_geom_gain(&mut self, k: f32) {
        self.geom_gain = k;
    }

    pub fn set_shading(&mut self, gamma: f32, alpha_test: Option<(u32, f32)>) {
        self.gamma = gamma;
        self.alpha_test = alpha_test;
    }

    /// Enable/disable the sun glare overlay (config override).
    pub fn set_lens_flare(&mut self, on: bool) {
        self.lens_flare = on;
    }

    pub fn set_environment(&mut self, fog: bool, sky: bool) {
        self.fog_enabled = fog;
        self.sky_enabled = sky;
    }

    /// Queue a raw pixel blit for the next frame (tests `THRASH_writerect`).
    /// Like `queue_write_rect`, but applied after the scene/HUD so tests can
    /// observe the pixels without the 3D pass covering them.
    /// Upload a locked window buffer so it lands **after** the scene/HUD
    /// (THRASH_unlockwindow semantics: the CPU copy wins over the frame).
    pub fn unlock_window_top(&mut self, lock: nfs4_gfx::thrash::WindowLock) {
        let w = lock.width;
        let h = lock.height;
        self.pending_rect_top = Some((0.0, 0.0, w, h, lock.pixels));
    }

    pub fn queue_write_rect_top(&mut self, x: f32, y: f32, width: u32, height: u32, rgba: Vec<u8>) {
        self.pending_rect_top = Some((x, y, width, height, rgba));
    }

    pub fn queue_write_rect(&mut self, x: f32, y: f32, width: u32, height: u32, rgba: Vec<u8>) {
        self.pending_rect = Some((x, y, width, height, rgba));
    }

    pub fn request_capture(&mut self, path: impl Into<std::path::PathBuf>) {
        self.thrash.capture_frame(path);
    }

    pub fn run_seconds(&self) -> f32 {
        self.start.elapsed().as_secs_f32()
    }
}
