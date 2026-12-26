use super::*;

impl Renderer {

    /// GPU fog: mode 0 off, 1 linear, 2 exp, 3 exp2 (see shader).
    /// Retail `[0x4B] FOG_DEPTH_NEAR` / `[0x4C] FOG_DEPTH_FAR`.
    pub fn set_fog_depth(&mut self, near: f32, far: f32) {
        self.fog_depth_near = near;
        self.fog_depth_far = far;
    }

    pub fn set_fog(&mut self, mode: u32, density: f32, near: f32, far: f32, color: [f32; 3]) {
        self.fog_mode = mode;
        self.fog_density = density.max(0.0);
        self.fog_near = near;
        self.fog_far = far.max(near + 1.0);
        self.fog_color = color;
    }

    /// Select the state-derived pipeline (vulkana d/z/c/b key).
    pub fn set_view_key(&mut self, key: crate::thrash::ViewStateKey) {
        self.view_key = key;
    }

    /// Gamma exponent for subsequent draws (THRASH state 46; 1.0 = off).
    pub fn set_gamma(&mut self, gamma: f32) {
        self.gamma = gamma.clamp(0.1, 4.0);
    }

    pub(crate) fn journal_visual_baseline(&self) -> crate::memjournal::VisualBaseline {
        use crate::memjournal::RectI;
        crate::memjournal::VisualBaseline {
            view_key: self.view_key,
            depth_bias: self.depth_bias,
            gamma: self.gamma,
            alpha_func: self.alpha_func,
            alpha_reference: self.alpha_reference,
            fog_mode: self.fog_mode,
            fog_density: self.fog_density,
            fog_near: self.fog_near,
            fog_far: self.fog_far,
            fog_depth_near: self.fog_depth_near,
            fog_depth_far: self.fog_depth_far,
            fog_color: self.fog_color,
            flags: self.flags,
            use_point: self.use_point,
            use_repeat: self.use_repeat,
            logical: RectI::from_vk(self.logical),
            hud_fit: self.hud_fit_rect.map(RectI::from_vk),
            scissor: self.scissor.map(RectI::from_vk),
            clear_color: self.clear_color,
            freeze_auto: self.freeze_auto,
        }
    }

    pub(crate) fn journal_restore_visual(&mut self, b: &crate::memjournal::VisualBaseline) {
        self.view_key = b.view_key;
        self.depth_bias = b.depth_bias;
        self.gamma = b.gamma;
        self.alpha_func = b.alpha_func;
        self.alpha_reference = b.alpha_reference;
        self.fog_mode = b.fog_mode;
        self.fog_density = b.fog_density;
        self.fog_near = b.fog_near;
        self.fog_far = b.fog_far;
        self.fog_depth_near = b.fog_depth_near;
        self.fog_depth_far = b.fog_depth_far;
        self.fog_color = b.fog_color;
        self.flags = b.flags;
        self.use_point = b.use_point;
        self.use_repeat = b.use_repeat;
        self.logical = b.logical.to_vk();
        self.hud_fit_rect = b.hud_fit.map(|r| r.to_vk());
        self.scissor = b.scissor.map(|r| r.to_vk());
        self.clear_color = b.clear_color;
        self.freeze_auto = b.freeze_auto;
        self.viewport_dirty = true;
    }

    /// Alpha test (THRASH states 36/64 + reference); func 0 disables it.
    /// Retail fragment flags (bit 1 alpha test, bit 2 perspective UV,
    /// bit 0 colour key, bit 3 specular, bit 4 opaque, bit 5 discard alpha 0).
    pub fn set_flags(&mut self, flags: u32) {
        self.flags = flags;
    }

    /// Replace all fragment flag bits except bit2 (owned by the game
    /// Perspective poll in Renderer::set_perspective_correction).  Mirrors
    /// retail sub_10034C30 bits 0/1/3/4/5.
    pub fn set_non_perspective_flags(&mut self, bits: u32) {
        self.flags = (self.flags & 4) | (bits & !4);
    }

    /// Toggle retail fragment flag bit 2 (Perspective texture correction,
    /// polled from game global MEMORY[0x7C3D58] by 0x100179D0).
    pub fn set_perspective_correction(&mut self, on: bool) {
        if on {
            self.flags |= 4;
        } else {
            self.flags &= !4;
        }
    }

    pub fn set_alpha_test(&mut self, func: u32, reference: f32) {
        self.alpha_func = func;
        self.alpha_reference = reference.clamp(0.0, 1.0);
    }

    /// Set the NDC depth bias for subsequent draws (THRASH state 24).
    pub fn set_depth_bias(&mut self, bias: f32) {
        self.depth_bias = bias;
    }

    /// Round381: values for Vulkan vkCmdSetDepthBias (retail pipeline448).
    /// Signature matches Vk: (constantFactor, slopeFactor, clamp).  Whether
    /// bias is enabled is part of ViewStateKey.depth_bias_enable (pipeline
    /// rasterization state); these values are dynamic state applied every draw.
    pub fn set_dynamic_depth_bias(&mut self, constant_factor: f32, slope_factor: f32, clamp: f32) {
        self.depth_bias_constant = constant_factor;
        self.depth_bias_slope = slope_factor;
        self.depth_bias_clamp = clamp;
    }

    /// Enable/disable the per-frame colour+depth clear (`THRASH_clearwindow`
    /// decides; the load slide presents without clearing).
    pub fn set_clear_enabled(&mut self, enabled: bool) {
        self.clear_enabled = enabled;
    }

    /// Snapshot the current frame into a texture at the next end_frame.
    pub fn request_freeze(&mut self) {
        self.freeze_request = true;
    }

    pub fn freeze_texture(&self) -> Option<TextureId> {
        self.freeze_tex
    }

    /// Snapshot the busiest frame of the load slide (at most three tries); the
    /// busiest frame is the one that carries the track card.
    /// Diagnostics: cumulative draws into overlay layers 1/2 and into layer 2's
    /// HUD-fit viewport.
    pub fn overlay_draw_diag(&self) -> (u32, u32, u32) {
        (
            self.overlay_draw_counts[0],
            self.overlay_draw_counts[1],
            self.hud_fit_draws,
        )
    }

    /// Diagnostics for the load-slide backdrop capture.
    pub fn freeze_debug(&self) -> (u32, u32, u32, bool) {
        (
            self.freeze_attempts,
            self.freeze_best,
            self.draw_calls,
            self.freeze_tex.is_some(),
        )
    }

    pub fn set_freeze_auto(&mut self, enabled: bool) {
        if enabled && !self.freeze_auto {
            // A new load phase: drop any card snapshot from the previous load.
            self.discard_freeze_texture();
        }
        if !enabled {
            self.freeze_best = 0;
            self.freeze_attempts = 0;
        }
        self.freeze_auto = enabled;
    }

    /// Set the logical game viewport (4:3 letterbox inside the swapchain).
    /// Current logical viewport (physics: what the shader divides by).
    pub fn logical_rect(&self) -> (u32, u32, u32, u32) {
        (
            self.logical.offset.x as u32,
            self.logical.offset.y as u32,
            self.logical.extent.width,
            self.logical.extent.height,
        )
    }

    pub fn set_logical_rect(&mut self, x: u32, y: u32, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.viewport_dirty = true;
        self.logical = vk::Rect2D {
            offset: vk::Offset2D {
                x: x as i32,
                y: y as i32,
            },
            extent: vk::Extent2D { width, height },
        };
    }

    /// Restrict subsequent draws to a screen-space rectangle.
    pub fn set_scissor(&mut self, rect: Option<vk::Rect2D>) {
        self.scissor = rect;
    }

    /// Set the race HUD vertex-fit area used for the overlay layer-2 pass.
    pub fn set_hud_fit_area(&mut self, area: Option<(u32, u32, u32, u32)>) {
        self.hud_fit_rect = area.map(|(x, y, w, h)| vk::Rect2D {
            offset: vk::Offset2D {
                x: x as i32,
                y: y as i32,
            },
            extent: vk::Extent2D {
                width: w,
                height: h,
            },
        });
    }

    pub(super) fn active_layer_rect(&self) -> vk::Rect2D {
        if matches!(self.render_pass_phase, RenderPassPhase::Overlay(2)) {
            if let Some(r) = self.hud_fit_rect {
                return r;
            }
        }
        self.logical
    }
}
