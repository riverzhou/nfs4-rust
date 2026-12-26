use super::*;

impl Renderer {

    /// Round 736: record the per-sample depth probe right after the main pass.
    /// One compute dispatch reads all 8 samples of the MSAA D32 depth view and
    /// stores them into the host-visible buffer; the host reads it after the
    /// queue goes idle (see end_frame).
    pub(super) fn record_depth_dump(&mut self, cb: vk::CommandBuffer) {
        // Only probe the frame that is actually being captured (capture_path /
        // readback are armed right before the engine renders the last frame).
        if self.depth_dump_recorded || (self.capture_path.is_none() && !self.readback) {
            return;
        }
        self.depth_dump_recorded = true;
        let Some(d) = self.depth_dump.as_ref() else {
            return;
        };
        unsafe {
            let barrier = vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL)
                .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .image(self.depth_image)
                .subresource_range(
                    vk::ImageSubresourceRange::default()
                        .aspect_mask(vk::ImageAspectFlags::DEPTH)
                        .base_mip_level(0)
                        .level_count(1)
                        .base_array_layer(0)
                        .layer_count(1),
                )
                .src_access_mask(vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE)
                .dst_access_mask(vk::AccessFlags::SHADER_READ);
            let color_barrier = vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
                .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .image(self.msaa_color_image)
                .subresource_range(
                    vk::ImageSubresourceRange::default()
                        .aspect_mask(vk::ImageAspectFlags::COLOR)
                        .base_mip_level(0)
                        .level_count(1)
                        .base_array_layer(0)
                        .layer_count(1),
                )
                .src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)
                .dst_access_mask(vk::AccessFlags::SHADER_READ);
            self.device.cmd_pipeline_barrier(
                cb,
                vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS
                    | vk::PipelineStageFlags::LATE_FRAGMENT_TESTS
                    | vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
                vk::PipelineStageFlags::COMPUTE_SHADER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[barrier, color_barrier],
            );
            self.device
                .cmd_bind_pipeline(cb, vk::PipelineBindPoint::COMPUTE, d.pipeline);
            self.device.cmd_bind_descriptor_sets(
                cb,
                vk::PipelineBindPoint::COMPUTE,
                d.layout,
                0,
                &[d.set],
                &[],
            );
            self.device
                .cmd_dispatch(cb, DEPTH_DUMP_W.div_ceil(8), DEPTH_DUMP_H.div_ceil(8), 1);
            let bb = vk::BufferMemoryBarrier::default()
                .src_access_mask(vk::AccessFlags::SHADER_WRITE)
                .dst_access_mask(vk::AccessFlags::HOST_READ)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .buffer(d.buffer)
                .offset(0)
                .size(vk::WHOLE_SIZE);
            self.device.cmd_pipeline_barrier(
                cb,
                vk::PipelineStageFlags::COMPUTE_SHADER,
                vk::PipelineStageFlags::HOST,
                vk::DependencyFlags::empty(),
                &[],
                &[bb],
                &[],
            );
        }
    }

    pub fn end_frame(&mut self) -> Result<()> {
        if draw_count_env() {
            let n = DRAWS.swap(0, std::sync::atomic::Ordering::Relaxed);
            log::info!("draws this frame: {n}");
        }
        // Close whichever pass is open and always finish the swapchain image
        // in PRESENT_SRC_KHR through the composite render pass (retail
        // 0x1002A3A0 / 0x1002E210).  If composite_overlay was already called,
        // the pass phase is Closed and this is a no-op.
        self.finish_overlay_to_present(None)?;
        unsafe {
            let cb = self.command_buffers[self.frame];

            // Persistent frame copy for readrect/screenshot (retail 0x1002AE80
            // / 0x1002B490): copy the completed swapchain image into our own
            // TRANSFER_SRC|TRANSFER_DST image, then restore PRESENT_SRC.
            if self.swapchain_transfer_src {
                if let (Some(dst), Some(_memory)) = (self.frame_copy_image, self.frame_copy_memory)
                {
                    let src = self.swapchain_images[self.current_image];
                    let range = vk::ImageSubresourceRange::default()
                        .aspect_mask(vk::ImageAspectFlags::COLOR)
                        .level_count(1)
                        .layer_count(1);
                    let old_dst = self.frame_copy_layout;
                    transition_image(
                        &self.device,
                        cb,
                        src,
                        vk::ImageLayout::PRESENT_SRC_KHR,
                        vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                        range,
                    );
                    transition_frame_copy(
                        &self.device,
                        cb,
                        dst,
                        old_dst,
                        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                        range,
                    );
                    let region = vk::ImageCopy::default()
                        .src_subresource(
                            vk::ImageSubresourceLayers::default()
                                .aspect_mask(vk::ImageAspectFlags::COLOR)
                                .mip_level(0)
                                .base_array_layer(0)
                                .layer_count(1),
                        )
                        .dst_subresource(
                            vk::ImageSubresourceLayers::default()
                                .aspect_mask(vk::ImageAspectFlags::COLOR)
                                .mip_level(0)
                                .base_array_layer(0)
                                .layer_count(1),
                        )
                        .extent(vk::Extent3D {
                            width: self.extent.width,
                            height: self.extent.height,
                            depth: 1,
                        });
                    self.device.cmd_copy_image(
                        cb,
                        src,
                        vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                        dst,
                        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                        &[region],
                    );
                    transition_frame_copy(
                        &self.device,
                        cb,
                        dst,
                        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                        vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                        range,
                    );
                    transition_image(
                        &self.device,
                        cb,
                        src,
                        vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                        vk::ImageLayout::PRESENT_SRC_KHR,
                        range,
                    );
                    self.frame_copy_layout = vk::ImageLayout::TRANSFER_SRC_OPTIMAL;
                }
            }

            // Optional frame capture: copy the presented image into a host
            // visible buffer before handing it to the presentation engine.
            let mut capture = None;
            // Freeze/capture read the swapchain image as TRANSFER_SRC; only
            // valid when the swapchain was created with TRANSFER_SRC usage.
            let want_freeze = self.swapchain_transfer_src
                && (self.freeze_request
                    || (self.freeze_auto
                        && self.freeze_attempts < 600
                        && self.draw_calls > self.freeze_best
                        // The load-slide track card may be just one or two
                        // THRASH draws; the old >8 threshold never captured it
                        // and the backdrop was lost (black screen with only
                        // the progress bar).  Capture the busiest of the first
                        // 30 load frames (progress-bar-only frames have fewer
                        // draws than the card frame).
                        && self.draw_calls > 0));
            if want_freeze {
                self.freeze_best = self.draw_calls;
                self.freeze_attempts += 1;
                // GPU-side copy of the frame into the snapshot texture: no
                // readback, which used to cost ~0.4 s per attempt.
                unsafe {
                    let range = vk::ImageSubresourceRange::default()
                        .aspect_mask(vk::ImageAspectFlags::COLOR)
                        .level_count(1)
                        .layer_count(1);
                    let (w, h) = (self.extent.width, self.extent.height);
                    let id = match self.freeze_tex {
                        Some(id)
                            if self.textures[id.0 as usize].width == w
                                && self.textures[id.0 as usize].height == h =>
                        {
                            id
                        }
                        _ => {
                            let id = self.create_target_texture(w, h)?;
                            self.freeze_tex = Some(id);
                            self.freeze_ready = false;
                            id
                        }
                    };
                    let dst = self.textures[id.0 as usize].image;
                    let src = self.swapchain_images[self.current_image];
                    transition_image(
                        &self.device,
                        cb,
                        src,
                        vk::ImageLayout::PRESENT_SRC_KHR,
                        vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                        range,
                    );
                    transition_image(
                        &self.device,
                        cb,
                        dst,
                        if self.freeze_ready {
                            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL
                        } else {
                            vk::ImageLayout::UNDEFINED
                        },
                        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                        range,
                    );
                    let blit = vk::ImageBlit::default()
                        .src_subresource(
                            vk::ImageSubresourceLayers::default()
                                .aspect_mask(vk::ImageAspectFlags::COLOR)
                                .mip_level(0)
                                .base_array_layer(0)
                                .layer_count(1),
                        )
                        .src_offsets([
                            vk::Offset3D { x: 0, y: 0, z: 0 },
                            vk::Offset3D {
                                x: w as i32,
                                y: h as i32,
                                z: 1,
                            },
                        ])
                        .dst_subresource(
                            vk::ImageSubresourceLayers::default()
                                .aspect_mask(vk::ImageAspectFlags::COLOR)
                                .mip_level(0)
                                .base_array_layer(0)
                                .layer_count(1),
                        )
                        .dst_offsets([
                            vk::Offset3D { x: 0, y: 0, z: 0 },
                            vk::Offset3D {
                                x: w as i32,
                                y: h as i32,
                                z: 1,
                            },
                        ]);
                    self.device.cmd_blit_image(
                        cb,
                        src,
                        vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                        dst,
                        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                        &[blit],
                        vk::Filter::NEAREST,
                    );
                    transition_image(
                        &self.device,
                        cb,
                        dst,
                        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                        vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                        range,
                    );
                    transition_image(
                        &self.device,
                        cb,
                        src,
                        vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                        vk::ImageLayout::PRESENT_SRC_KHR,
                        range,
                    );
                    self.freeze_ready = true;
                    self.freeze_request = false;
                    // draw_range only samples images present in ready_images;
                    // the GPU-side freeze blit already transitioned dst to
                    // SHADER_READ_ONLY_OPTIMAL.
                    self.ready_images.insert(dst);
                }
            }
            let want_capture =
                self.swapchain_transfer_src && (self.capture_path.is_some() || self.readback);
            if want_capture {
                let path = self.capture_path.take();
                let extent = self.extent;
                let bytes = extent.width as u64 * extent.height as u64 * 4;
                let staging = self.device.create_buffer(
                    &vk::BufferCreateInfo::default()
                        .size(bytes)
                        .usage(vk::BufferUsageFlags::TRANSFER_DST)
                        .sharing_mode(vk::SharingMode::EXCLUSIVE),
                    None,
                )?;
                let req = self.device.get_buffer_memory_requirements(staging);
                let props = self
                    .instance
                    .get_physical_device_memory_properties(self.physical);
                let memory = allocate_memory(
                    &self.instance,
                    &self.device,
                    self.physical,
                    &req,
                    &props,
                    vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
                )?;
                self.device.bind_buffer_memory(staging, memory, 0)?;
                let range = vk::ImageSubresourceRange::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .level_count(1)
                    .layer_count(1);
                let image = self.swapchain_images[self.current_image];
                transition_image(
                    &self.device,
                    cb,
                    image,
                    vk::ImageLayout::PRESENT_SRC_KHR,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    range,
                );
                let region = vk::BufferImageCopy::default()
                    .buffer_offset(0)
                    .buffer_row_length(0)
                    .buffer_image_height(0)
                    .image_subresource(
                        vk::ImageSubresourceLayers::default()
                            .aspect_mask(vk::ImageAspectFlags::COLOR)
                            .mip_level(0)
                            .base_array_layer(0)
                            .layer_count(1),
                    )
                    .image_offset(vk::Offset3D { x: 0, y: 0, z: 0 })
                    .image_extent(vk::Extent3D {
                        width: extent.width,
                        height: extent.height,
                        depth: 1,
                    });
                self.device.cmd_copy_image_to_buffer(
                    cb,
                    image,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    staging,
                    &[region],
                );
                transition_image(
                    &self.device,
                    cb,
                    image,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    vk::ImageLayout::PRESENT_SRC_KHR,
                    range,
                );
                capture = Some((path, staging, memory, bytes));
            }

            self.device.end_command_buffer(cb)?;

            let wait_semaphores = [self.image_available[self.frame]];
            let wait_stages = [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
            let signal_semaphores = [self.render_finished[self.current_image]];
            let cbs = [cb];
            let submit = vk::SubmitInfo::default()
                .wait_semaphores(&wait_semaphores)
                .wait_dst_stage_mask(&wait_stages)
                .command_buffers(&cbs)
                .signal_semaphores(&signal_semaphores);
            // Re-signal contract: a submitted frame owns the fence; a failed
            // submit marks the device lost so the next begin_frame does not
            // wait 2 s on an unsignalled fence.
            if let Err(e) = self
                .device
                .reset_fences(&[self.in_flight[self.frame]])
            {
                self.mark_device_lost("reset fence before submit");
                return Err(e.into());
            }
            if let Err(e) = self
                .device
                .queue_submit(self.queue, &[submit], self.in_flight[self.frame])
            {
                self.mark_device_lost("queue submit");
                return Err(e.into());
            }

            // Round 736: read the per-sample depth probe back to the host once.
            if self.depth_dump_recorded && !self.depth_dump_written {
                if let Some(d) = self.depth_dump.as_ref() {
                    self.device.queue_wait_idle(self.queue)?;
                    let ptr = self
                        .device
                        .map_memory(d.memory, 0, d.bytes, vk::MemoryMapFlags::empty())?;
                    let data =
                        std::slice::from_raw_parts(ptr as *const u8, d.bytes as usize).to_vec();
                    self.device.unmap_memory(d.memory);
                    std::fs::write(&d.path, &data)?;
                    let cptr = self.device.map_memory(
                        d.color_memory,
                        0,
                        d.color_bytes,
                        vk::MemoryMapFlags::empty(),
                    )?;
                    let cdata = std::slice::from_raw_parts(
                        cptr as *const u8,
                        d.color_bytes as usize,
                    )
                    .to_vec();
                    self.device.unmap_memory(d.color_memory);
                    let mut cpath = d.path.clone().into_os_string();
                    cpath.push(".color");
                    std::fs::write(std::path::PathBuf::from(cpath), &cdata)?;
                    log::info!(
                        "[DEBUG] MSAA depth probe wrote {} bytes (depth) + {} bytes (color) to {}",
                        d.bytes,
                        d.color_bytes,
                        d.path.display()
                    );
                }
                self.depth_dump_written = true;
            }

            if let Some((path, staging, memory, bytes)) = capture {
                self.device.queue_wait_idle(self.queue)?;
                let ptr = self
                    .device
                    .map_memory(memory, 0, bytes, vk::MemoryMapFlags::empty())?
                    as *const u8;
                let data = std::slice::from_raw_parts(ptr, bytes as usize);
                let bgra = self.format == vk::Format::B8G8R8A8_UNORM
                    || self.format == vk::Format::B8G8R8A8_SRGB;
                let mut rgba = Vec::with_capacity(data.len());
                for px in data.as_chunks::<4>().0 {
                    if bgra {
                        rgba.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
                    } else {
                        rgba.extend_from_slice(px);
                    }
                }
                self.device.unmap_memory(memory);
                self.device.destroy_buffer(staging, None);
                self.device.free_memory(memory, None);
                if self.readback {
                    self.last_frame_size = (self.extent.width, self.extent.height);
                    self.last_frame = rgba.clone();
                }
                if let Some(path) = path {
                    write_png(&path, self.extent.width, self.extent.height, &rgba)?;
                    log::info!("captured frame to {}", path.display());
                }

                if want_freeze {
                    let (w, h) = (self.extent.width, self.extent.height);
                    // A CPU readback snapshot replaces the GPU-side copy from
                    // the same frame; release the old texture instead of
                    // orphaning it in renderer.textures.
                    self.discard_freeze_texture();
                    self.freeze_tex = Some(self.create_texture(w, h, &rgba)?);
                    self.freeze_ready = true;
                }
            }

            let limit = frame_limit_fps();
            if limit > 0 {
                let period = std::time::Duration::from_nanos(1_000_000_000u64 / limit as u64);
                let now = std::time::Instant::now();
                let five = period.saturating_mul(5);
                match self.pace_base {
                    Some(base) if now.saturating_duration_since(base) <= five => {
                        let target = base + period;
                        if now < target {
                            sleep_precise(target - now);
                        }
                        while std::time::Instant::now() < target {
                            std::thread::yield_now();
                        }
                        let after = std::time::Instant::now();
                        self.pace_base = Some(if after.saturating_duration_since(target) <= five {
                            target
                        } else {
                            after
                        });
                    }
                    _ => {
                        // Large gap / first frame: resync to now without
                        // sleeping (retail qword_110A5150 = now).
                        self.pace_base = Some(now);
                    }
                }
            } else {
                self.pace_base = None;
            }
            let present = self.swapchain_fn.queue_present(
                self.queue,
                &vk::PresentInfoKHR::default()
                    .wait_semaphores(&signal_semaphores)
                    .swapchains(&[self.swapchain])
                    .image_indices(&[self.current_image as u32]),
            );
            let mut presentation_rebuilt = false;
            match present {
                Ok(false) => {}
                Ok(true) | Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                    self.recreate_swapchain()?;
                    presentation_rebuilt = true;
                }
                Err(vk::Result::ERROR_SURFACE_LOST_KHR) => {
                    log::warn!("present surface lost; recreating surface");
                    self.recover_surface()?;
                    presentation_rebuilt = true;
                }
                Err(vk::Result::ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT) => {
                    #[cfg(windows)]
                    {
                        if self.fse_supported && self.hwnd != 0 {
                            let ok = acquire_fse_with_retry(
                                &self.instance,
                                &self.device,
                                self.swapchain,
                                self.hwnd,
                            );
                            self.fse_active = ok;
                            log::info!(
                                "[WINDOW] exclusive mode lost; reacquire result={} active={}.",
                                if ok {
                                    0
                                } else {
                                    vk::Result::ERROR_UNKNOWN.as_raw()
                                },
                                ok as u8
                            );
                        }
                    }
                    #[cfg(not(windows))]
                    {
                        log::warn!("full-screen exclusive mode lost; reacquiring");
                    }
                }
                Err(vk::Result::ERROR_DEVICE_LOST) => {
                    self.mark_device_lost("vkQueuePresentKHR");
                    return Ok(());
                }
                Err(e) => return Err(e.into()),
            }
            if self.acquire_suboptimal && !presentation_rebuilt {
                // Retail 0x1003D590: present OK while acquire reported
                // VK_SUBOPTIMAL_KHR -> sub_10034DF0("suboptimal-acquire")
                // rebuilds the presentation chain after the frame.
                log::info!("presentation rebuild after suboptimal acquire");
                self.recreate_swapchain()?;
            }
            self.acquire_suboptimal = false;
            self.frame += 1;
            if self.frame == MAX_FRAMES_IN_FLIGHT {
                self.frame = 0;
            }
            self.frame_index += 1;
            if self.recreate {
                self.recreate_swapchain()?;
                self.recreate = false;
            }
        }
        Ok(())
    }
}
