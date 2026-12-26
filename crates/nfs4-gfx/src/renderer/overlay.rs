use super::*;

impl Renderer {

    /// Retail 0x10028410: remember DEVICE_LOST and suspend rendering without
    /// repeatedly logging/submitting doomed work.
    pub(super) fn mark_device_lost(&mut self, op: &str) {
        if !self.device_lost {
            log::error!("[VULKAN] Device lost during {op}; rendering is suspended.");
        }
        self.device_lost = true;
    }

    // ---------------------------------------------------------------------
    // Split race overlay/HUD layer infrastructure (retail 0x1002E5E0,
    // 0x1002E030, 0x1002E210, 0x10029E80, 0x1002A130, 0x1002A3A0).
    // ---------------------------------------------------------------------

    pub(super) unsafe fn destroy_overlay_resources(&mut self) {
        for fb in self.overlay_composite_framebuffers.drain(..) {
            self.device.destroy_framebuffer(fb, None);
        }
        for layer in self.overlay_layers.drain(..) {
            self.device.destroy_framebuffer(layer.framebuffer, None);
            self.device.destroy_image_view(layer.view, None);
            self.device.destroy_image(layer.image, None);
            self.device.free_memory(layer.memory, None);
        }
        for (_, pipeline) in self.overlay_pipelines.drain() {
            self.device.destroy_pipeline(pipeline, None);
        }
        if self.overlay_composite_pipeline != vk::Pipeline::null() {
            self.device
                .destroy_pipeline(self.overlay_composite_pipeline, None);
            self.overlay_composite_pipeline = vk::Pipeline::null();
        }
        if self.overlay_composite_layout != vk::PipelineLayout::null() {
            self.device
                .destroy_pipeline_layout(self.overlay_composite_layout, None);
            self.overlay_composite_layout = vk::PipelineLayout::null();
        }
        if self.overlay_descriptor_pool != vk::DescriptorPool::null() {
            self.device
                .destroy_descriptor_pool(self.overlay_descriptor_pool, None);
            self.overlay_descriptor_pool = vk::DescriptorPool::null();
        }
        if self.overlay_descriptor_layout != vk::DescriptorSetLayout::null() {
            self.device
                .destroy_descriptor_set_layout(self.overlay_descriptor_layout, None);
            self.overlay_descriptor_layout = vk::DescriptorSetLayout::null();
        }
        if self.overlay_sampler != vk::Sampler::null() {
            self.device.destroy_sampler(self.overlay_sampler, None);
            self.overlay_sampler = vk::Sampler::null();
        }
        if self.overlay_layer_clear_pass != vk::RenderPass::null() {
            self.device
                .destroy_render_pass(self.overlay_layer_clear_pass, None);
            self.overlay_layer_clear_pass = vk::RenderPass::null();
        }
        if self.overlay_layer_load_pass != vk::RenderPass::null() {
            self.device
                .destroy_render_pass(self.overlay_layer_load_pass, None);
            self.overlay_layer_load_pass = vk::RenderPass::null();
        }
        if self.overlay_composite_pass != vk::RenderPass::null() {
            self.device
                .destroy_render_pass(self.overlay_composite_pass, None);
            self.overlay_composite_pass = vk::RenderPass::null();
        }
        self.overlay_state.reset();
        self.render_pass_phase = RenderPassPhase::Closed;
    }

    pub(super) unsafe fn create_overlay_swapchain_resources(&mut self) -> Result<()> {
        if self.extent.width == 0 || self.extent.height == 0 || self.swapchain_views.is_empty() {
            return Ok(());
        }
        for _ in 0..2 {
            let layer = create_overlay_layer(
                &self.instance,
                &self.device,
                self.physical,
                self.extent,
                self.format,
                self.overlay_layer_clear_pass,
            )?;
            self.overlay_layers.push(layer);
        }
        let layouts = [self.overlay_descriptor_layout; 2];
        let sets = self.device.allocate_descriptor_sets(
            &vk::DescriptorSetAllocateInfo::default()
                .descriptor_pool(self.overlay_descriptor_pool)
                .set_layouts(&layouts),
        )?;
        for (i, set) in sets.into_iter().enumerate() {
            let view = self.overlay_layers[i].view;
            let image_info = [vk::DescriptorImageInfo::default()
                .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .image_view(view)];
            let sampler_info = [vk::DescriptorImageInfo::default().sampler(self.overlay_sampler)];
            let writes = [
                vk::WriteDescriptorSet::default()
                    .dst_set(set)
                    .dst_binding(0)
                    .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                    .image_info(&image_info),
                vk::WriteDescriptorSet::default()
                    .dst_set(set)
                    .dst_binding(1)
                    .descriptor_type(vk::DescriptorType::SAMPLER)
                    .image_info(&sampler_info),
            ];
            self.device.update_descriptor_sets(&writes, &[]);
            self.overlay_layers[i].descriptor = set;
        }
        for &view in self.swapchain_views.iter() {
            let attachments = [view];
            let framebuffer = self.device.create_framebuffer(
                &vk::FramebufferCreateInfo::default()
                    .render_pass(self.overlay_composite_pass)
                    .attachments(&attachments)
                    .width(self.extent.width.max(1))
                    .height(self.extent.height.max(1))
                    .layers(1),
                None,
            )?;
            self.overlay_composite_framebuffers.push(framebuffer);
        }
        Ok(())
    }

    pub(super) unsafe fn try_init_overlay_resources(&mut self) -> Result<()> {
        self.overlay_layer_clear_pass =
            create_overlay_layer_render_pass(&self.device, self.format, false)?;
        self.overlay_layer_load_pass =
            create_overlay_layer_render_pass(&self.device, self.format, true)?;
        self.overlay_composite_pass =
            create_overlay_composite_render_pass(&self.device, self.format)?;
        self.overlay_descriptor_layout = create_overlay_descriptor_layout(&self.device)?;
        self.overlay_descriptor_pool = create_overlay_descriptor_pool(&self.device)?;
        self.overlay_sampler = create_overlay_sampler(&self.device)?;
        let set_layouts = [self.overlay_descriptor_layout];
        self.overlay_composite_layout = self.device.create_pipeline_layout(
            &vk::PipelineLayoutCreateInfo::default().set_layouts(&set_layouts),
            None,
        )?;
        let composite_spv = read_spv(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/overlay_composite.spv"
        )))?;
        self.overlay_composite_pipeline = create_overlay_composite_pipeline(
            &self.device,
            self.pipeline_cache,
            self.overlay_composite_pass,
            self.overlay_composite_layout,
            &composite_spv,
        )?;
        let thrash_spv = read_spv(include_bytes!(concat!(env!("OUT_DIR"), "/thrash.spv")))?;
        self.overlay_pipelines = create_overlay_pipelines(
            &self.device,
            self.pipeline_cache,
            self.overlay_layer_clear_pass,
            self.pipeline_layout,
            &thrash_spv,
        )?;
        if self.extent.width > 0 && self.extent.height > 0 && !self.swapchain_views.is_empty() {
            self.create_overlay_swapchain_resources()?;
        }
        Ok(())
    }

    pub(super) unsafe fn init_overlay_resources(&mut self) -> Result<()> {
        self.destroy_overlay_resources();
        let result = self.try_init_overlay_resources();
        if result.is_err() {
            self.destroy_overlay_resources();
        }
        result
    }

    pub(super) unsafe fn begin_overlay_layer_record(
        &mut self,
        layer: u8,
        mode: OverlayLayerPassMode,
    ) -> Result<()> {
        let idx = (layer - 1) as usize;
        let framebuffer = self.overlay_layers[idx].framebuffer;
        let render_pass = match mode {
            OverlayLayerPassMode::Clear => self.overlay_layer_clear_pass,
            OverlayLayerPassMode::Load => self.overlay_layer_load_pass,
        };
        let cb = self.command_buffers[self.frame];
        let clear_values = [vk::ClearValue {
            color: vk::ClearColorValue {
                float32: [0.0, 0.0, 0.0, 0.0],
            },
        }];
        let mut info = vk::RenderPassBeginInfo::default()
            .render_pass(render_pass)
            .framebuffer(framebuffer)
            .render_area(vk::Rect2D {
                offset: vk::Offset2D { x: 0, y: 0 },
                extent: self.extent,
            });
        if mode == OverlayLayerPassMode::Clear {
            info = info.clear_values(&clear_values);
        }
        self.device
            .cmd_begin_render_pass(cb, &info, vk::SubpassContents::INLINE);
        self.render_pass_phase = RenderPassPhase::Overlay(layer);
        let fit = if layer == 2 { self.hud_fit_rect } else { None };
        let rect = fit.unwrap_or(self.logical);
        let viewport = vk::Viewport {
            x: rect.offset.x as f32,
            y: rect.offset.y as f32,
            width: rect.extent.width as f32,
            height: rect.extent.height as f32,
            min_depth: 0.0,
            max_depth: 1.0,
        };
        self.device.cmd_set_viewport(cb, 0, &[viewport]);
        self.device.cmd_set_scissor(cb, 0, &[rect]);
        self.viewport_dirty = false;
        self.vertex_bind_dirty = true;
        self.index_bind_dirty = true;
        Ok(())
    }

    pub(super) unsafe fn record_composite_pass(&mut self, layers: &[u8]) -> Result<()> {
        let framebuffer = *self
            .overlay_composite_framebuffers
            .get(self.current_image)
            .ok_or_else(|| {
                anyhow!(
                    "overlay composite framebuffer unavailable for image {}",
                    self.current_image
                )
            })?;
        let cb = self.command_buffers[self.frame];
        let info = vk::RenderPassBeginInfo::default()
            .render_pass(self.overlay_composite_pass)
            .framebuffer(framebuffer)
            .render_area(vk::Rect2D {
                offset: vk::Offset2D { x: 0, y: 0 },
                extent: self.extent,
            });
        self.device
            .cmd_begin_render_pass(cb, &info, vk::SubpassContents::INLINE);
        self.render_pass_phase = RenderPassPhase::Composite;
        if !layers.is_empty() {
            let viewport = vk::Viewport {
                x: 0.0,
                y: 0.0,
                width: self.extent.width as f32,
                height: self.extent.height as f32,
                min_depth: 0.0,
                max_depth: 1.0,
            };
            let scissor = vk::Rect2D {
                offset: vk::Offset2D { x: 0, y: 0 },
                extent: self.extent,
            };
            self.device.cmd_set_viewport(cb, 0, &[viewport]);
            self.device.cmd_set_scissor(cb, 0, &[scissor]);
            self.device.cmd_bind_pipeline(
                cb,
                vk::PipelineBindPoint::GRAPHICS,
                self.overlay_composite_pipeline,
            );
            for &layer in layers {
                let idx = match layer {
                    1 => 0,
                    2 => 1,
                    _ => continue,
                };
                if idx >= self.overlay_layers.len() {
                    continue;
                }
                let descriptor = self.overlay_layers[idx].descriptor;
                self.device.cmd_bind_descriptor_sets(
                    cb,
                    vk::PipelineBindPoint::GRAPHICS,
                    self.overlay_composite_layout,
                    0,
                    &[descriptor],
                    &[],
                );
                self.device.cmd_draw(cb, 6, 1, 0, 0);
            }
        }
        self.device.cmd_end_render_pass(cb);
        self.render_pass_phase = RenderPassPhase::Closed;
        self.viewport_dirty = true;
        Ok(())
    }

    pub(super) fn finish_overlay_to_present(&mut self, layer1_used: Option<bool>) -> Result<()> {
        let used =
            layer1_used.unwrap_or(self.overlay_state.layer1_used) || self.overlay_state.layer1_used;
        let plan = plan_overlay_completion(self.render_pass_phase, used);
        if plan.end_open_pass {
            let was_main = matches!(self.render_pass_phase, RenderPassPhase::Main);
            unsafe {
                let cb = self.command_buffers[self.frame];
                self.device.cmd_end_render_pass(cb);
            }
            self.render_pass_phase = RenderPassPhase::Closed;
            if was_main {
                // Round 736: main pass closed without an overlay pass.
                let cb = self.command_buffers[self.frame];
                self.record_depth_dump(cb);
            }
        }
        if plan.run_composite_pass {
            let layers: &[u8] = if plan.draw_layers {
                overlay_composite_layers(plan.draw_layer1)
            } else {
                &[]
            };
            unsafe {
                self.record_composite_pass(layers)?;
            }
        }
        self.overlay_state.finish_composite();
        Ok(())
    }

    /// Retail 0x10029E80: finish the main pass (if open) and begin rendering
    /// into overlay layer `layer` (1 or 2; the HUD stage uses 2).
    pub fn begin_overlay_hud(&mut self, layer: u8) -> Result<()> {
        if layer != 1 && layer != 2 {
            return Err(anyhow!("invalid overlay layer {layer}"));
        }
        if self.overlay_layers.len() != 2
            || self.overlay_composite_framebuffers.len() <= self.current_image
        {
            return Err(anyhow!("overlay layer resources unavailable"));
        }
        match self.render_pass_phase {
            RenderPassPhase::Main => {
                unsafe {
                    let cb = self.command_buffers[self.frame];
                    self.device.cmd_end_render_pass(cb);
                }
                self.render_pass_phase = RenderPassPhase::Closed;
                // Round 736: the main pass just closed, the depth attachment is
                // final.  Record the optional per-sample depth probe here.
                let cb = self.command_buffers[self.frame];
                self.record_depth_dump(cb);
            }
            RenderPassPhase::Overlay(current) => {
                if current == layer {
                    if layer == 1 {
                        self.overlay_state.layer1_used = true;
                    }
                    return Ok(());
                }
                unsafe {
                    let cb = self.command_buffers[self.frame];
                    self.device.cmd_end_render_pass(cb);
                }
                self.render_pass_phase = RenderPassPhase::Closed;
            }
            RenderPassPhase::Closed => {
                return Err(anyhow!("begin_overlay_hud called outside an active frame"));
            }
            RenderPassPhase::Composite => {
                return Err(anyhow!(
                    "begin_overlay_hud called while composite pass is active"
                ));
            }
        }
        let mode = self.overlay_state.enter_layer(layer);
        unsafe { self.begin_overlay_layer_record(layer, mode) }
    }

    /// Retail 0x1002A130: switch between overlay layers; re-entering a layer
    /// uses its LOAD render pass, first entry uses CLEAR.
    pub fn switch_overlay_layer(&mut self, layer: u8) -> Result<()> {
        if layer == 0 {
            return Ok(());
        }
        if layer != 1 && layer != 2 {
            return Err(anyhow!("invalid overlay layer {layer}"));
        }
        if !self.overlay_state.active {
            return Ok(());
        }
        if self.overlay_state.current_layer == layer {
            if layer == 1 {
                self.overlay_state.layer1_used = true;
            }
            return Ok(());
        }
        if self.overlay_layers.len() != 2
            || self.overlay_composite_framebuffers.len() <= self.current_image
        {
            return Err(anyhow!("overlay layer resources unavailable"));
        }
        if !matches!(self.render_pass_phase, RenderPassPhase::Overlay(_)) {
            return Err(anyhow!("switch_overlay_layer without an overlay pass"));
        }
        unsafe {
            let cb = self.command_buffers[self.frame];
            self.device.cmd_end_render_pass(cb);
        }
        self.render_pass_phase = RenderPassPhase::Closed;
        let mode = self.overlay_state.enter_layer(layer);
        unsafe { self.begin_overlay_layer_record(layer, mode) }
    }

    /// Retail 0x1002A3A0: close the overlay/main pass, run the composite pass
    /// (layer1 only when used, then layer2) and leave the swapchain image in
    /// PRESENT_SRC_KHR.  With overlay disabled this performs an empty composite
    /// pass so the main pass result still reaches present layout.
    pub fn composite_overlay(&mut self, layer1_used: bool) -> Result<()> {
        self.finish_overlay_to_present(Some(layer1_used))
    }

    pub fn overlay_pass_active(&self) -> bool {
        self.overlay_state.active
    }

    pub fn current_overlay_layer(&self) -> u8 {
        self.overlay_state.current_layer
    }

    pub fn overlay_layer1_used(&self) -> bool {
        self.overlay_state.layer1_used
    }

    pub fn overlay_ready(&self) -> bool {
        self.overlay_layers.len() == 2
            && self.overlay_composite_framebuffers.len() == self.swapchain_views.len()
            && !self.overlay_composite_framebuffers.is_empty()
    }
}
