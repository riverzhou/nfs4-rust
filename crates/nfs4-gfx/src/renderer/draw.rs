use super::*;

impl Renderer {
    pub fn begin_frame(&mut self) -> Result<bool> {
        if self.device_lost {
            return Ok(false);
        }
        // Retail 0x10034F40 resets the overlay layer clear/load bookkeeping
        // (byte_1009460C/1009463C, byte_110CF76E) at the start of every frame.
        // It must never be done from update_texture_rect: that used to close
        // the phase mid-frame while the main render pass was still open.
        self.overlay_state.reset();
        self.render_pass_phase = RenderPassPhase::Closed;
        unsafe {
            let fence = self.in_flight[self.frame];
            // Bounded wait: a stalled GPU or a lost device must not freeze the
            // game's thread forever.
            match self.device.wait_for_fences(&[fence], true, 2_000_000_000) {
                Ok(()) => {
                    for old in self.retired_vertex_buffers.drain(..) {
                        old.destroy(&self.device);
                    }
                    for old in self.retired_index_buffers.drain(..) {
                        old.destroy(&self.device);
                    }
                }
                Err(vk::Result::TIMEOUT) => {
                    log::warn!("fence wait timed out; skipping frame");
                    return Ok(false);
                }
                Err(vk::Result::ERROR_DEVICE_LOST) => {
                    self.mark_device_lost("fence wait");
                    return Ok(false);
                }
                Err(e) => return Err(e.into()),
            }

            // Retail 0x10034F40: acquire OUT_OF_DATE/SURFACE_LOST/NOT_READY
            // rebuilds the presentation chain and retries at most twice, then
            // proceeds with the frame instead of dropping it.
            let image_index: u32;
            let acquire_suboptimal: bool;
            let mut rebuilds = 0u32;
            loop {
                let acquire = self.swapchain_fn.acquire_next_image(
                    self.swapchain,
                    u64::MAX,
                    self.image_available[self.frame],
                    vk::Fence::null(),
                );
                match acquire {
                    Ok((idx, suboptimal)) => {
                        image_index = idx;
                        acquire_suboptimal = suboptimal;
                        break;
                    }
                    Err(e)
                        if matches!(
                            e,
                            vk::Result::ERROR_OUT_OF_DATE_KHR
                                | vk::Result::ERROR_SURFACE_LOST_KHR
                                | vk::Result::NOT_READY
                        ) =>
                    {
                        if rebuilds >= 2 {
                            log::error!("image acquire still failed after presentation rebuild");
                            return Ok(false);
                        }
                        rebuilds += 1;
                        if e == vk::Result::ERROR_SURFACE_LOST_KHR {
                            log::warn!("acquire surface lost; recreating surface");
                            self.recover_surface()?;
                        } else {
                            if e == vk::Result::NOT_READY {
                                log::warn!(
                                    "acquire returned VK_NOT_READY; rebuilding WSI synchronization"
                                );
                            }
                            self.recreate_swapchain()?;
                        }
                    }
                    Err(vk::Result::ERROR_DEVICE_LOST) => {
                        self.mark_device_lost("vkAcquireNextImageKHR");
                        return Ok(false);
                    }
                    Err(e) => return Err(e.into()),
                }
            }
            if acquire_suboptimal {
                log::warn!("acquire suboptimal");
                self.acquire_suboptimal = true;
            } else {
                self.acquire_suboptimal = false;
            }

            // The main fence is reset immediately before queue_submit in
            // end_frame, not here: any error between begin_frame and submit
            // would otherwise leave it unsignalled and stall the next frame
            // forever.  Until submit it still carries the previous frame's
            // signal state, which is exactly what the wait above needs.
            let cb = self.command_buffers[self.frame];
            self.device
                .reset_command_buffer(cb, vk::CommandBufferResetFlags::empty())?;
            self.device.begin_command_buffer(
                cb,
                &vk::CommandBufferBeginInfo::default()
                    .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;

            let clear_values = [
                vk::ClearValue {
                    color: vk::ClearColorValue {
                        float32: self.clear_color,
                    },
                },
                vk::ClearValue {
                    depth_stencil: vk::ClearDepthStencilValue {
                        depth: 1.0,
                        stencil: 0,
                    },
                },
            ];
            let rp = vk::RenderPassBeginInfo::default()
                .render_pass(self.render_pass)
                .framebuffer(self.framebuffers[image_index as usize])
                .render_area(vk::Rect2D {
                    offset: vk::Offset2D { x: 0, y: 0 },
                    extent: self.extent,
                })
                .clear_values(&clear_values);
            self.device
                .cmd_begin_render_pass(cb, &rp, vk::SubpassContents::INLINE);
            self.render_pass_phase = RenderPassPhase::Main;

            if self.clear_enabled {
                let color = vk::ClearAttachment::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .color_attachment(0)
                    .clear_value(vk::ClearValue {
                        color: vk::ClearColorValue {
                            float32: self.clear_color,
                        },
                    });
                let depth = vk::ClearAttachment::default()
                    .aspect_mask(vk::ImageAspectFlags::DEPTH)
                    .color_attachment(1)
                    .clear_value(vk::ClearValue {
                        depth_stencil: vk::ClearDepthStencilValue {
                            depth: 1.0,
                            stencil: 0,
                        },
                    });
                let rect = vk::ClearRect::default()
                    .rect(vk::Rect2D {
                        offset: vk::Offset2D { x: 0, y: 0 },
                        extent: self.extent,
                    })
                    .base_array_layer(0)
                    .layer_count(1);
                self.device
                    .cmd_clear_attachments(cb, &[color, depth], &[rect]);
            }

            let viewport = vk::Viewport {
                x: self.logical.offset.x as f32,
                y: self.logical.offset.y as f32,
                width: self.logical.extent.width as f32,
                height: self.logical.extent.height as f32,
                min_depth: 0.0,
                max_depth: 1.0,
            };
            self.device.cmd_set_viewport(cb, 0, &[viewport]);
            self.device.cmd_set_scissor(cb, 0, &[self.logical]);
            self.scissor = None;
            self.hud_fit_rect = None;

            let vb = [self.vertex_buffers[self.frame].buffer];
            self.device.cmd_bind_vertex_buffers(cb, 0, &vb, &[0]);
            self.device.cmd_bind_index_buffer(
                cb,
                self.index_buffers[self.frame].buffer,
                0,
                vk::IndexType::UINT32,
            );

            self.vertex_cursor = 0;
            self.index_cursor = 0;
            self.vertex_bind_dirty = false;
            self.index_bind_dirty = false;
            self.uniform_cursor = 0;
            self.current_pipeline = None;
            self.draw_calls = 0;
            self.triangles = 0;
            self.current_image = image_index as usize;
            Ok(true)
        }
    }

    /// Append vertices to the per-frame vertex buffer; returns the index of
    /// the first vertex (relative to the buffer start).
    pub fn push_vertices(&mut self, vertices: &[Rvx]) -> Option<u32> {
        let bytes = bytemuck::cast_slice::<Rvx, u8>(vertices);
        let needed = self.vertex_cursor + bytes.len() as u64;
        if needed > self.vertex_buffers[self.frame].size {
            unsafe {
                let old_size = self.vertex_buffers[self.frame].size;
                let chunk = 4 * 1024 * 1024u64;
                let new_size = ((needed + chunk - 1) / chunk * chunk).max(old_size * 2);
                let mem_props = self
                    .instance
                    .get_physical_device_memory_properties(self.physical);
                let new_buffer = match Buffer::new(
                    &self.instance,
                    &self.device,
                    self.physical,
                    new_size,
                    vk::BufferUsageFlags::VERTEX_BUFFER,
                    &mem_props,
                ) {
                    Ok(b) => b,
                    Err(e) => {
                        log::warn!("THRASH vertex storage expand failed: {e}");
                        return None;
                    }
                };
                let copy_len = self.vertex_cursor.min(old_size) as usize;
                if copy_len != 0 {
                    std::ptr::copy_nonoverlapping(
                        self.vertex_buffers[self.frame].mapped,
                        new_buffer.mapped,
                        copy_len,
                    );
                }
                let old = std::mem::replace(&mut self.vertex_buffers[self.frame], new_buffer);
                self.retired_vertex_buffers.push(old);
                self.vertex_bind_dirty = true;
                let buffers = self.vertex_buffers.len();
                log::info!(
                    "[VULKAN] Vertex storage expanded to {} buffers ({} bytes).",
                    buffers,
                    new_size
                );
            }
        }
        let first = (self.vertex_cursor / size_of::<Rvx>() as u64) as u32;
        unsafe {
            let buffer = &self.vertex_buffers[self.frame];
            std::ptr::copy_nonoverlapping(
                bytes.as_ptr(),
                buffer.mapped.add(self.vertex_cursor as usize),
                bytes.len(),
            );
        }
        self.vertex_cursor += bytes.len() as u64;
        Some(first)
    }

    /// Append indices to the per-frame index buffer; returns the index of the
    /// first element.
    pub fn push_indices(&mut self, indices: &[u32]) -> Option<u32> {
        let bytes = bytemuck::cast_slice::<u32, u8>(indices);
        let needed = self.index_cursor + bytes.len() as u64;
        if needed > self.index_buffers[self.frame].size {
            unsafe {
                let old_size = self.index_buffers[self.frame].size;
                let chunk = 1024 * 1024u64;
                let new_size = ((needed + chunk - 1) / chunk * chunk).max(old_size * 2);
                let mem_props = self
                    .instance
                    .get_physical_device_memory_properties(self.physical);
                let new_buffer = match Buffer::new(
                    &self.instance,
                    &self.device,
                    self.physical,
                    new_size,
                    vk::BufferUsageFlags::INDEX_BUFFER,
                    &mem_props,
                ) {
                    Ok(b) => b,
                    Err(e) => {
                        log::warn!("THRASH index storage expand failed: {e}");
                        return None;
                    }
                };
                let copy_len = self.index_cursor.min(old_size) as usize;
                if copy_len != 0 {
                    std::ptr::copy_nonoverlapping(
                        self.index_buffers[self.frame].mapped,
                        new_buffer.mapped,
                        copy_len,
                    );
                }
                let old = std::mem::replace(&mut self.index_buffers[self.frame], new_buffer);
                self.retired_index_buffers.push(old);
                self.index_bind_dirty = true;
                log::info!(
                    "THRASH index storage expanded: {} -> {} bytes",
                    old_size,
                    new_size
                );
            }
        }
        let first = (self.index_cursor / size_of::<u32>() as u64) as u32;
        unsafe {
            let buffer = &self.index_buffers[self.frame];
            std::ptr::copy_nonoverlapping(
                bytes.as_ptr(),
                buffer.mapped.add(self.index_cursor as usize),
                bytes.len(),
            );
        }
        self.index_cursor += bytes.len() as u64;
        Some(first)
    }

    /// Draw previously pushed vertices/indices with one texture.
    pub fn draw_range(
        &mut self,
        first_vertex: u32,
        first_index: u32,
        index_count: u32,
        texture: TextureId,
        tint: [f32; 4],
        ui: bool,
    ) -> Result<()> {
        if index_count == 0 {
            return Ok(());
        }
        // Validate caller-supplied ranges against what was actually uploaded
        // this frame.  `draw()` checks its indices before deferring to this
        // path, but `ThrashDriver::draw_indices` (the public engine path) does
        // not; without robust-buffer-access an out-of-range index would fetch
        // past the frame ring.
        {
            let idx_end = (first_index as u64)
                .checked_add(index_count as u64)
                .and_then(|n| n.checked_mul(4));
            let vertex_count = self.vertex_cursor / std::mem::size_of::<crate::Rvx>() as u64;
            let indices_ok = idx_end.is_some_and(|end| end <= self.index_cursor);
            let indices = if indices_ok {
                unsafe {
                    std::slice::from_raw_parts(
                        (self.index_buffers[self.frame].mapped as *const u32)
                            .add(first_index as usize),
                        index_count as usize,
                    )
                }
            } else {
                &[][..]
            };
            if !indices_ok
                || indices
                    .iter()
                    .any(|&i| first_vertex as u64 + i as u64 >= vertex_count)
            {
                log::warn!(
                    "THRASH draw_range: range out of bounds (first_index={first_index}, index_count={index_count}, first_vertex={first_vertex}); dropping draw"
                );
                return Ok(());
            }
        }
        // The reference capture carries 576 draws in its frame; counting ours makes
        // the two comparable without a frame debugger.
        if draw_count_env() {
            DRAWS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        unsafe {
            let cb = self.command_buffers[self.frame];
            log::trace!("draw_range: pipeline");
            // The game's view_key already encodes the actual depth/zwrite/
            // cull/blend state.  Retail 0x100346D0 keeps using the cull/blend
            // table for depth-disabled draws; only zfunc is forced to 0
            // because create_pipelines registers depthless keys only with
            // zfunc=0.  (Do not override cull/blend with fixed values here.)
            let _ = ui;
            let base_key = {
                let mut key = self.view_key;
                if !key.depth {
                    key.zfunc = 0;
                }
                key
            };
            let p = if matches!(self.render_pass_phase, RenderPassPhase::Overlay(_)) {
                // Retail 0x100346D0: when byte_110CF76E is active the layer
                // pipeline table ignores depth/Z state and indexes only
                // cull (0..2) x blend (0..4).
                let overlay_key = crate::thrash::ViewStateKey {
                    depth: false,
                    zwrite: false,
                    cull: base_key.cull,
                    blend: base_key.blend,
                    zfunc: 3,
                    depth_bias_enable: false,
                };
                let fallback_key = crate::thrash::ViewStateKey {
                    depth: false,
                    zwrite: false,
                    cull: 0,
                    blend: 1,
                    zfunc: 3,
                    depth_bias_enable: false,
                };
                match self
                    .overlay_pipelines
                    .get(&overlay_key)
                    .or_else(|| self.overlay_pipelines.get(&fallback_key))
                {
                    Some(pipeline) => *pipeline,
                    None => return Ok(()),
                }
            } else {
                let fallback = crate::thrash::ViewStateKey {
                    depth: true,
                    zwrite: true,
                    cull: 0,
                    blend: 1,
                    zfunc: 3,
                    depth_bias_enable: false,
                };
                *self
                    .pipelines
                    .get(&base_key)
                    .unwrap_or_else(|| &self.pipelines[&fallback])
            };
            if let RenderPassPhase::Overlay(l) = self.render_pass_phase {
                if let Some(slot) = self.overlay_draw_counts.get_mut(l as usize - 1) {
                    *slot = slot.saturating_add(1);
                }
                if l == 2 && self.hud_fit_rect.is_some() {
                    self.hud_fit_draws = self.hud_fit_draws.saturating_add(1);
                }
            }
            self.device
                .cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, p);
            let tex_id = if (texture.0 as usize) < self.textures.len()
                && !self.textures[texture.0 as usize].dead
            {
                texture
            } else {
                self.white_texture
            };
            let tex = &self.textures[tex_id.0 as usize];
            // Every upload is submitted immediately (8-slot ring), so an
            // image that never reached SHADER_READ_ONLY must not be sampled.
            if !self.ready_images.contains(&tex.image) {
                return Ok(());
            }
            if self.uniform_cursor + self.uniform_stride > self.uniform_buffer.size {
                log::warn!("THRASH uniform ring exhausted; dropping draw");
                return Ok(());
            }
            // Retail HUD-stage (layer-2) viewport = the centred 4:3 "vertex-fit"
            // area (0x10029DA0) and the shader's screenSize follows the current
            // viewport (area width 2880 at 3840).  With screenSize=3840 the
            // viewport would scale x by 0.75 again (too narrow).
            let (scr_w, scr_h) = match self.hud_fit_rect {
                Some(r) if matches!(self.render_pass_phase, RenderPassPhase::Overlay(2)) => {
                    (r.extent.width, r.extent.height)
                }
                _ => (self.logical.extent.width, self.logical.extent.height),
            };
            let fog_color = [self.fog_color[0], self.fog_color[1], self.fog_color[2], 1.0];
            let push = PushUniform {
                viewport: [scr_w as f32, scr_h as f32],
                _pad: [0.0; 2],
                tint,
                params: [
                    self.depth_bias,
                    self.gamma,
                    self.alpha_reference,
                    self.alpha_func as f32,
                ],
                fog_color,
                fog_params: [
                    self.fog_mode as f32,
                    self.fog_density,
                    self.fog_near,
                    self.fog_far,
                ],
                flags: self.flags,
                // Round713: runtime 1.0 optimization barrier for ndc_from_px.
                one: 1.0,
                fog_depth: [self.fog_depth_near, self.fog_depth_far],
            };
            let data = bytemuck::bytes_of(&push);
            std::ptr::copy_nonoverlapping(
                data.as_ptr(),
                self.uniform_buffer.mapped.add(self.uniform_cursor as usize),
                data.len(),
            );
            let dynamic_offset = self.uniform_cursor as u32;
            log::trace!("draw_range: descriptor offset {dynamic_offset}");
            let descriptor = if self.use_repeat {
                self.repeat_descriptor(tex_id, self.use_point)?
            } else if self.use_point {
                self.point_descriptor(tex_id)?
            } else {
                tex.descriptor
            };
            self.device.cmd_bind_descriptor_sets(
                cb,
                vk::PipelineBindPoint::GRAPHICS,
                self.pipeline_layout,
                0,
                &[descriptor],
                &[dynamic_offset],
            );
            if self.viewport_dirty {
                let rect = self.active_layer_rect();
                let vp = vk::Viewport {
                    x: rect.offset.x as f32,
                    y: rect.offset.y as f32,
                    width: rect.extent.width as f32,
                    height: rect.extent.height as f32,
                    min_depth: 0.0,
                    max_depth: 1.0,
                };
                self.device.cmd_set_viewport(cb, 0, &[vp]);
                self.viewport_dirty = false;
            }
            if let Some(rect) = self.scissor {
                self.device.cmd_set_scissor(cb, 0, &[rect]);
            } else {
                self.device
                    .cmd_set_scissor(cb, 0, &[self.active_layer_rect()]);
            }
            if self.vertex_bind_dirty {
                let vb = [self.vertex_buffers[self.frame].buffer];
                self.device.cmd_bind_vertex_buffers(cb, 0, &vb, &[0]);
                self.vertex_bind_dirty = false;
            }
            if self.index_bind_dirty {
                self.device.cmd_bind_index_buffer(
                    cb,
                    self.index_buffers[self.frame].buffer,
                    0,
                    vk::IndexType::UINT32,
                );
                self.index_bind_dirty = false;
            }
            log::trace!("draw_range: draw {index_count} idx at {first_index}/{first_vertex}");
            // Round381: retail sets dynamic depth bias for pipeline448
            // (vkCmdSetDepthBias constant=-1,slope=0,clamp=0) and resets to 0
            // after those draws.  BiasEnable is a pipeline variant selected by
            // ViewStateKey.depth_bias_enable; dynamic values apply to all draws.
            self.device.cmd_set_depth_bias(
                cb,
                self.depth_bias_constant,
                self.depth_bias_clamp,
                self.depth_bias_slope,
            );
            // Round453 debug-only actual Vulkan draw trace (env activated; default untouched).
            if let Some(path) = draw_trace_path() {
                use std::io::Write;
                use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
                static STARTED: AtomicBool = AtomicBool::new(false);
                static ORDER: AtomicU64 = AtomicU64::new(0);
                let frame_ok = draw_trace_frame_filter()
                    .map(|f| f == self.frame_index)
                    .unwrap_or(true);
                if frame_ok {
                    let first = !STARTED.swap(true, Ordering::Relaxed);
                    // Round557: a fresh process starts a fresh capture file.  The
                    // old first-open append left the previous process's records
                    // concatenated ahead of this run (same frame/order reset),
                    // which made the gate see two captures as one duplicate group.
                    let mut opts = std::fs::OpenOptions::new();
                    opts.create(true).write(true);
                    if first {
                        opts.truncate(true);
                    } else {
                        opts.append(true);
                    }
                    if let Ok(mut f) = opts.open(&path) {
                        let order = ORDER.fetch_add(1, Ordering::Relaxed);
                        let idx_ptr = self.index_buffers[self.frame].mapped as *const u32;
                        let vb_ptr = self.vertex_buffers[self.frame].mapped;
                        let mut bytes: Vec<u8> = Vec::with_capacity(index_count as usize * 32);
                        for k in 0..index_count as usize {
                            let idx = *idx_ptr.add(first_index as usize + k) as usize;
                            let vi = first_vertex as usize + idx;
                            let src = vb_ptr.add(vi * std::mem::size_of::<crate::Rvx>());
                            let raw = std::slice::from_raw_parts(src, 32);
                            bytes.extend_from_slice(raw);
                        }
                        let _ = f.write_all(&(self.frame_index as u64).to_le_bytes());
                        let _ = f.write_all(&order.to_le_bytes());
                        let mut ph = std::collections::hash_map::DefaultHasher::new();
                        std::hash::Hash::hash(&format!("{p:?}"), &mut ph);
                        let pint = std::hash::Hasher::finish(&ph);
                        let _ = f.write_all(&pint.to_le_bytes());
                        let _ = f.write_all(&(index_count).to_le_bytes());
                        let _ = f.write_all(&first_index.to_le_bytes());
                        let _ = f.write_all(&first_vertex.to_le_bytes());
                        let _ = f.write_all(&(self.extent.width).to_le_bytes());
                        let _ = f.write_all(&(self.extent.height).to_le_bytes());
                        // v2 state tuple: view_key6, flags4, gamma4, alpha4, phase1, scissor(4i32+1), viewport(4f32)
                        let _ = f.write_all(&[
                            self.view_key.depth as u8,
                            self.view_key.zwrite as u8,
                            self.view_key.cull,
                            self.view_key.blend,
                            self.view_key.zfunc,
                            self.view_key.depth_bias_enable as u8,
                        ]);
                        let _ = f.write_all(&self.flags.to_le_bytes());
                        let _ = f.write_all(&self.gamma.to_bits().to_le_bytes());
                        let _ = f.write_all(&self.alpha_func.to_le_bytes());
                        let _ = f.write_all(&self.alpha_reference.to_bits().to_le_bytes());
                        let phase = match self.render_pass_phase {
                            RenderPassPhase::Closed => 0u8,
                            RenderPassPhase::Main => 1,
                            RenderPassPhase::Overlay(n) => 2u8.saturating_add(n),
                            RenderPassPhase::Composite => 255,
                        };
                        let _ = f.write_all(&[phase]);
                        if let Some(r) = self.scissor {
                            let _ = f.write_all(&r.offset.x.to_le_bytes());
                            let _ = f.write_all(&r.offset.y.to_le_bytes());
                            let _ = f.write_all(&r.extent.width.to_le_bytes());
                            let _ = f.write_all(&r.extent.height.to_le_bytes());
                            let _ = f.write_all(&[1]);
                        } else {
                            let _ = f.write_all(&[0u8; 17]);
                        }
                        // v3: actual bound viewport floats, texture id/dims, descriptor hash, phase/scissor still above.
                        let arect = self.active_layer_rect();
                        let _ = f.write_all(&(arect.offset.x as f32).to_bits().to_le_bytes());
                        let _ = f.write_all(&(arect.offset.y as f32).to_bits().to_le_bytes());
                        let _ = f.write_all(&(arect.extent.width as f32).to_bits().to_le_bytes());
                        let _ = f.write_all(&(arect.extent.height as f32).to_bits().to_le_bytes());
                        let tinfo = &self.textures[tex_id.0 as usize];
                        let _ = f.write_all(&tex_id.0.to_le_bytes());
                        let _ = f.write_all(&tinfo.width.to_le_bytes());
                        let _ = f.write_all(&tinfo.height.to_le_bytes());
                        let mut dh = std::collections::hash_map::DefaultHasher::new();
                        std::hash::Hash::hash(&format!("{:?}", tinfo.descriptor), &mut dh);
                        let _ = f.write_all(&std::hash::Hasher::finish(&dh).to_le_bytes());
                        let _ = f.write_all(&bytes);
                    }
                }
            }
            self.device
                .cmd_draw_indexed(cb, index_count, 1, first_index, first_vertex as i32, 0);
        }
        self.uniform_cursor += self.uniform_stride;
        self.draw_calls += 1;
        self.triangles += index_count / 3;
        Ok(())
    }

    /// Convenience: upload and draw in one call.
    pub fn draw(
        &mut self,
        vertices: &[Rvx],
        indices: &[u32],
        texture: TextureId,
        tint: [f32; 4],
        ui: bool,
    ) -> Result<()> {
        if vertices.is_empty() || indices.is_empty() {
            return Ok(());
        }
        if indices.iter().any(|&i| i as usize >= vertices.len()) {
            // Never submit an out-of-range index: robust-buffer-access is not
            // guaranteed on every driver and a bad index can fault the GPU.
            use std::sync::atomic::{AtomicU32, Ordering};
            static WARNED: AtomicU32 = AtomicU32::new(0);
            if WARNED.fetch_add(1, Ordering::Relaxed) < 8 {
                log::warn!(
                    "dropping draw with out-of-range index (verts={}, indices={})",
                    vertices.len(),
                    indices.len()
                );
            }
            return Ok(());
        }
        let (Some(first_vertex), Some(first_index)) =
            (self.push_vertices(vertices), self.push_indices(indices))
        else {
            return Ok(());
        };
        self.draw_range(
            first_vertex,
            first_index,
            indices.len() as u32,
            texture,
            tint,
            ui,
        )
    }

    /// Retail 0x10029270 movie CPU-surface pass: save the current pipeline
    /// state, force clamp sampler + depth/zwrite/cull/alpha-test/state706/
    /// specular off (retail 0x10034B50..0x10034BC0 helpers), draw the quad,
    /// then restore the game-visible state.  Blend preset 0 is NOT "blend
    /// disabled": retail creates every pipeline with blendEnable=1, and preset
    /// 0/1 both map to SRC_ALPHA / ONE_MINUS_SRC_ALPHA (see
    /// `retail_frame1493_pipelines_all_enable_blending`).
    pub fn draw_movie(
        &mut self,
        vertices: &[Rvx],
        indices: &[u32],
        texture: TextureId,
        tint: [f32; 4],
    ) -> Result<()> {
        let saved_view = self.view_key;
        let saved_flags = self.flags;
        let saved_alpha = self.alpha_func;
        let saved_point = self.use_point;
        let saved_repeat = self.use_repeat;
        // Preset 0 is retail's standard blend; the movie pass resets its
        // state to this preset, not to a blend-disabled pipeline (none exists).
        self.view_key = crate::thrash::ViewStateKey {
            depth: false,
            zwrite: false,
            cull: 0,
            blend: 0,
            zfunc: 0,
            depth_bias_enable: false,
        };
        // Keep bit2 (Perspective poll, 0x10034C30) and clear colour-key,
        // alpha-test, specular, opaque-force and discard-alpha bits.
        self.flags &= 4;
        self.alpha_func = 0;
        self.use_point = false;
        self.use_repeat = false;
        let result = self.draw(vertices, indices, texture, tint, false);
        self.view_key = saved_view;
        self.flags = saved_flags;
        self.alpha_func = saved_alpha;
        self.use_point = saved_point;
        self.use_repeat = saved_repeat;
        result
    }

    /// Clear the depth buffer inside a screen-space rectangle so a secondary
    /// view (rear-view mirror) can depth-test against its own geometry.
    pub fn clear_depth_rect(&mut self, x: u32, y: u32, w: u32, h: u32) {
        if w == 0 || h == 0 {
            return;
        }
        unsafe {
            let cb = self.command_buffers[self.frame];
            let value = vk::ClearValue {
                depth_stencil: vk::ClearDepthStencilValue {
                    depth: 1.0,
                    stencil: 0,
                },
            };
            let attachment = vk::ClearAttachment::default()
                .aspect_mask(vk::ImageAspectFlags::DEPTH)
                .color_attachment(1)
                .clear_value(value);
            let rect = vk::ClearRect::default()
                .rect(vk::Rect2D {
                    offset: vk::Offset2D {
                        x: x as i32,
                        y: y as i32,
                    },
                    extent: vk::Extent2D {
                        width: w,
                        height: h,
                    },
                })
                .base_array_layer(0)
                .layer_count(1);
            self.device
                .cmd_clear_attachments(cb, &[attachment], &[rect]);
        }
    }

    /// Select nearest-neighbour sampling for subsequent draws (HUD art).
    pub fn set_point_filter(&mut self, on: bool) {
        self.use_point = on;
    }

    /// Retail state 13: value 1 selects the repeat sampler, anything else the
    /// clamp sampler (sub_100316D0 descriptor sets).
    pub fn set_texture_address_repeat(&mut self, on: bool) {
        self.use_repeat = on;
    }

    /// Descriptor for `texture` using the point sampler (created on demand).
    pub(super) fn point_descriptor(&mut self, id: TextureId) -> Result<vk::DescriptorSet> {
        if let Some(d) = self.point_descriptors.get(&id.0) {
            return Ok(*d);
        }
        let tex = self
            .textures
            .get(id.0 as usize)
            .filter(|t| !t.dead)
            .ok_or_else(|| anyhow!("invalid THRASH texture descriptor"))?;
        let set_layouts = [self.descriptor_layout];
        let set_info = vk::DescriptorSetAllocateInfo::default()
            .descriptor_pool(self.descriptor_pool)
            .set_layouts(&set_layouts);
        let descriptor = unsafe { self.device.allocate_descriptor_sets(&set_info) }?[0];
        let image_info = [vk::DescriptorImageInfo::default()
            .image_view(tex.view)
            .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
        let sampler_info = [vk::DescriptorImageInfo::default().sampler(self.point_sampler)];
        let buffer_info = [vk::DescriptorBufferInfo::default()
            .buffer(self.uniform_buffer.buffer)
            .offset(0)
            .range(UNIFORM_DATA_SIZE)];
        let writes = [
            vk::WriteDescriptorSet::default()
                .dst_set(descriptor)
                .dst_binding(0)
                .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                .image_info(&image_info),
            vk::WriteDescriptorSet::default()
                .dst_set(descriptor)
                .dst_binding(1)
                .descriptor_type(vk::DescriptorType::SAMPLER)
                .image_info(&sampler_info),
            vk::WriteDescriptorSet::default()
                .dst_set(descriptor)
                .dst_binding(2)
                .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC)
                .buffer_info(&buffer_info),
        ];
        unsafe { self.device.update_descriptor_sets(&writes, &[]) };
        self.point_descriptors.insert(id.0, descriptor);
        Ok(descriptor)
    }

    pub(super) fn repeat_descriptor(
        &mut self,
        id: TextureId,
        point: bool,
    ) -> Result<vk::DescriptorSet> {
        let key = (id.0, point);
        if let Some(d) = self.repeat_descriptors.get(&key) {
            return Ok(*d);
        }
        let tex = self
            .textures
            .get(id.0 as usize)
            .filter(|t| !t.dead)
            .ok_or_else(|| anyhow!("invalid THRASH texture descriptor"))?;
        let sampler = if point {
            self.point_repeat_sampler
        } else {
            self.repeat_sampler
        };
        let set_layouts = [self.descriptor_layout];
        let set_info = vk::DescriptorSetAllocateInfo::default()
            .descriptor_pool(self.descriptor_pool)
            .set_layouts(&set_layouts);
        let descriptor = unsafe { self.device.allocate_descriptor_sets(&set_info) }?[0];
        let image_info = [vk::DescriptorImageInfo::default()
            .image_view(tex.view)
            .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
        let sampler_info = [vk::DescriptorImageInfo::default().sampler(sampler)];
        let buffer_info = [vk::DescriptorBufferInfo::default()
            .buffer(self.uniform_buffer.buffer)
            .offset(0)
            .range(UNIFORM_DATA_SIZE)];
        let writes = [
            vk::WriteDescriptorSet::default()
                .dst_set(descriptor)
                .dst_binding(0)
                .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                .image_info(&image_info),
            vk::WriteDescriptorSet::default()
                .dst_set(descriptor)
                .dst_binding(1)
                .descriptor_type(vk::DescriptorType::SAMPLER)
                .image_info(&sampler_info),
            vk::WriteDescriptorSet::default()
                .dst_set(descriptor)
                .dst_binding(2)
                .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC)
                .buffer_info(&buffer_info),
        ];
        unsafe { self.device.update_descriptor_sets(&writes, &[]) };
        self.repeat_descriptors.insert(key, descriptor);
        Ok(descriptor)
    }
}
