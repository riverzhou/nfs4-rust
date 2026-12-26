use super::platform;
use super::*;

impl Renderer {
    /// Wait for all submitted queue work (THRASH_sync(nonzero)).
    pub fn wait_idle(&self) {
        unsafe {
            let _ = self.device.device_wait_idle();
        }
    }

    /// Retail THRASH_restore: reset the pacing limiter and ensure the queue is
    /// idle before the next mode/frame transition.
    pub fn restore_reset(&mut self) {
        unsafe {
            let _ = self.device.device_wait_idle();
        }
        self.pace_base = None;
    }

    pub fn extent(&self) -> vk::Extent2D {
        self.extent
    }

    /// Ask for the next presented frame to be written as a PNG.
    pub fn request_capture(&mut self, path: impl Into<PathBuf>) {
        self.capture_path = Some(path.into());
    }

    /// Mark the swapchain for recreation at the end of the current frame
    /// (used when the game's triple-buffer option changes at a mode boundary).
    pub fn request_swapchain_recreate(&mut self) {
        self.recreate = true;
    }

    /// Retail THRASH_setvideomode resets qword_110A5150/qword_110CF758
    /// (pacer target baselines) and byte_110CF760 on every mode change.
    pub fn reset_pacing(&mut self) {
        self.pace_base = None;
    }

    pub fn request_resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        if self.window_size != (width, height) {
            self.window_size = (width, height);
            self.recreate = true;
        }
    }

    pub(super) unsafe fn release_fullscreen_exclusive(&mut self) {
        self.platform
            .release_fullscreen_exclusive(&self.instance, &self.device, self.swapchain);
    }

    /// Handle VK_ERROR_SURFACE_LOST_KHR: rebuild the VkSurface from the
    /// current HWND when possible (Windows), otherwise just rebuild the
    /// swapchain.  Mirrors retail 0x1003D590's surface-lost/out-of-date
    /// recovery path (recreate swapchain-dependent state, keep device).
    pub(super) unsafe fn recover_surface(&mut self) -> Result<()> {
        if platform::recover_native_surface(self)? {
            return Ok(());
        }
        self.recreate_swapchain()
    }

    pub(super) unsafe fn recreate_swapchain(&mut self) -> Result<()> {
        let (w, h) = self.window_size;
        if w == 0 || h == 0 {
            return Ok(());
        }
        self.device.device_wait_idle()?;
        let depth_dump_path = self.take_depth_dump();
        self.destroy_overlay_resources();
        if let Some(image) = self.frame_copy_image.take() {
            self.device.destroy_image(image, None);
        }
        if let Some(memory) = self.frame_copy_memory.take() {
            self.device.free_memory(memory, None);
        }
        self.frame_copy_layout = vk::ImageLayout::UNDEFINED;
        for fb in self.framebuffers.drain(..) {
            self.device.destroy_framebuffer(fb, None);
        }
        for view in self.swapchain_views.drain(..) {
            self.device.destroy_image_view(view, None);
        }
        self.release_fullscreen_exclusive();
        self.swapchain_fn.destroy_swapchain(self.swapchain, None);
        self.swapchain = vk::SwapchainKHR::null();
        self.device.destroy_image_view(self.depth_view, None);
        self.device.destroy_image(self.depth_image, None);
        self.device.free_memory(self.depth_memory, None);
        self.depth_view = vk::ImageView::null();
        self.depth_image = vk::Image::null();
        self.depth_memory = vk::DeviceMemory::null();
        // Any failure from here on leaves null (never stale) handles; stop the
        // frame loop with device_lost until a complete rebuild succeeds.
        self.device_lost = true;

        let caps = self
            .surface_fn
            .get_physical_device_surface_capabilities(self.physical, self.surface)?;
        let extent = choose_extent(&caps, w, h);
        let present_mode = self.present_mode;
        let present_modes = self
            .surface_fn
            .get_physical_device_surface_present_modes(self.physical, self.surface)?;
        log::info!(
            "[VULKAN] Creating swapchain: {}x{}",
            extent.width,
            extent.height
        );
        let created = self.platform.create_swapchain(
            &self.instance,
            &self.device,
            &self.swapchain_fn,
            &caps,
            self.surface,
            self.format,
            extent,
            &present_modes,
            present_mode,
            triple_buffer_enabled(),
        )?;
        self.swapchain = created.swapchain;
        self.swapchain_images = created.images;
        self.present_mode = created.present_mode;
        self.min_image_count = created.min_image_count;
        self.platform.set_fse_active(created.fse_active);
        self.extent = extent;
        self.swapchain_transfer_src = caps
            .supported_usage_flags
            .contains(vk::ImageUsageFlags::TRANSFER_SRC);
        if self.swapchain_transfer_src {
            match create_frame_copy(
                &self.instance,
                &self.device,
                self.physical,
                extent,
                self.format,
            ) {
                Ok((image, memory)) => {
                    self.frame_copy_image = Some(image);
                    self.frame_copy_memory = Some(memory);
                    self.frame_copy_extent = extent;
                    self.frame_copy_format = self.format;
                }
                Err(e) => {
                    log::warn!("persistent frame copy recreate failed: {e:#}");
                }
            }
        }
        // Present semaphores are per swapchain image (retail 0x1002E470);
        // rebuild them after an image-count/extent change.
        for s in self.render_finished.drain(..) {
            self.device.destroy_semaphore(s, None);
        }
        let semaphore_info = vk::SemaphoreCreateInfo::default();
        let present_semaphores = self.swapchain_images.len().max(1);
        for i in 0..present_semaphores {
            let semaphore = self
                .device
                .create_semaphore(&semaphore_info, None)
                .map_err(|e| {
                    log::error!(
                        "[VULKAN] failed to create present semaphore {}/{}.",
                        i + 1,
                        present_semaphores
                    );
                    e
                })?;
            self.render_finished.push(semaphore);
        }
        log::info!(
            "[VULKAN] presentation semaphores: acquire=1 present={}.",
            self.render_finished.len()
        );
        self.swapchain_views =
            create_image_views(&self.device, &self.swapchain_images, self.format)?;
        let (di, dm, dv) = create_depth(
            &self.instance,
            &self.device,
            self.physical,
            extent,
            pick_depth_format(&self.instance, self.physical),
            self.sample_count,
        )?;
        self.depth_image = di;
        self.depth_memory = dm;
        self.depth_view = dv;
        // Recreate the MSAA colour target for the new extent.
        self.device.destroy_image_view(self.msaa_color_view, None);
        self.device.destroy_image(self.msaa_color_image, None);
        self.device.free_memory(self.msaa_color_memory, None);
        self.msaa_color_view = vk::ImageView::null();
        self.msaa_color_image = vk::Image::null();
        self.msaa_color_memory = vk::DeviceMemory::null();
        let (mi, mm, mv) = create_color_target(
            &self.instance,
            &self.device,
            self.physical,
            extent,
            self.format,
            self.sample_count,
        )?;
        self.msaa_color_image = mi;
        self.msaa_color_memory = mm;
        self.msaa_color_view = mv;
        self.framebuffers = create_framebuffers(
            &self.device,
            &self.render_pass,
            &self.swapchain_views,
            self.msaa_color_view,
            self.depth_view,
            extent,
        )?;
        self.init_overlay_resources()?;
        self.rebuild_depth_dump(depth_dump_path)?;
        // The device is usable again once every swapchain-dependent target and
        // the probe have been rebuilt (also clears a transient prior failure).
        self.device_lost = false;
        log::info!("swapchain recreated: {}x{}", extent.width, extent.height);
        Ok(())
    }
}
