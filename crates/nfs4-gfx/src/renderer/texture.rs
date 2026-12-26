use super::*;

impl Renderer {
    pub fn white_texture(&self) -> TextureId {
        self.white_texture
    }

    /// Upload an RGBA8 image and return a handle usable by the draw calls.
    pub fn create_texture(&mut self, width: u32, height: u32, rgba: &[u8]) -> Result<TextureId> {
        if width == 0 || height == 0 {
            return Err(anyhow!("texture with zero dimension"));
        }
        let expected = (width as usize) * (height as usize) * 4;
        if rgba.len() < expected {
            return Err(anyhow!(
                "texture data too short: {} < {expected}",
                rgba.len()
            ));
        }
        // Retail 0x100338D0/0x10033AC0 reuse cached textures with the same
        // dimensions instead of recreating image/view/descriptor resources.
        if let Some(pos) = self
            .texture_cache
            .iter()
            .position(|t| t.width == width && t.height == height)
        {
            let cached = self.texture_cache.remove(pos);
            if let Err(e) = unsafe {
                self.upload_image(
                    cached.image,
                    width,
                    height,
                    &rgba[..expected],
                    vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                )
            } {
                // A post-submit fence error marks the device lost while the
                // cached image may still be referenced by the pending upload;
                // never destroy it in that case (leak until process teardown).
                if !self.device_lost {
                    unsafe {
                        if cached.descriptor != vk::DescriptorSet::null() {
                            let sets = [cached.descriptor];
                            let _ = self
                                .device
                                .free_descriptor_sets(self.descriptor_pool, &sets);
                        }
                        self.device.destroy_image_view(cached.view, None);
                        self.device.destroy_image(cached.image, None);
                        self.device.free_memory(cached.memory, None);
                    }
                    self.uploaded_images.remove(&cached.image);
                    self.ready_images.remove(&cached.image);
                }
                return Err(e);
            }
            let id = TextureId(self.textures.len() as u32);
            self.textures.push(Texture {
                dead: false,
                ..cached
            });
            log::debug!("reused cached texture {width}x{height} as id {}", id.0);
            return Ok(id);
        }
        unsafe {
            let mut owner = TextureCleanup::new();
            let result = (|| -> Result<TextureId> {
                // Retail generates a mip chain only when both dimensions are > 64
                // (sub_1002C1C0); its log reports "mips=9" for a 256x256 upload.
                let levels = retail_mip_levels(width, height);
                let image_info = vk::ImageCreateInfo::default()
                    .image_type(vk::ImageType::TYPE_2D)
                    .format(vk::Format::R8G8B8A8_UNORM)
                    .extent(vk::Extent3D {
                        width,
                        height,
                        depth: 1,
                    })
                    .mip_levels(levels)
                    .array_layers(1)
                    .samples(vk::SampleCountFlags::TYPE_1)
                    .tiling(vk::ImageTiling::OPTIMAL)
                    .usage(
                        vk::ImageUsageFlags::SAMPLED
                            | vk::ImageUsageFlags::TRANSFER_DST
                            | vk::ImageUsageFlags::TRANSFER_SRC,
                    )
                    .sharing_mode(vk::SharingMode::EXCLUSIVE)
                    .initial_layout(vk::ImageLayout::UNDEFINED);
                let image = self.device.create_image(&image_info, None)?;
                owner.image = image;
                let req = self.device.get_image_memory_requirements(image);
                let mem_props = self
                    .instance
                    .get_physical_device_memory_properties(self.physical);
                let memory = allocate_memory(
                    &self.instance,
                    &self.device,
                    self.physical,
                    &req,
                    &mem_props,
                    vk::MemoryPropertyFlags::DEVICE_LOCAL,
                )?;
                owner.memory = memory;
                self.device.bind_image_memory(image, memory, 0)?;

                let view_info = vk::ImageViewCreateInfo::default()
                    .image(image)
                    .view_type(vk::ImageViewType::TYPE_2D)
                    .format(vk::Format::R8G8B8A8_UNORM)
                    .subresource_range(
                        vk::ImageSubresourceRange::default()
                            .aspect_mask(vk::ImageAspectFlags::COLOR)
                            .base_mip_level(0)
                            .level_count(levels)
                            .base_array_layer(0)
                            .layer_count(1),
                    );
                let view = self.device.create_image_view(&view_info, None)?;
                owner.view = view;

                // Allocate/write the descriptor *before* the first async upload:
                // after `upload_image` succeeds the GPU may already reference the
                // image, so there must be no fallible step that could destroy it.
                let set_layouts = [self.descriptor_layout];
                let set_info = vk::DescriptorSetAllocateInfo::default()
                    .descriptor_pool(self.descriptor_pool)
                    .set_layouts(&set_layouts);
                let descriptor = self.device.allocate_descriptor_sets(&set_info)?[0];
                owner.descriptor = descriptor;
                let image_info = [vk::DescriptorImageInfo::default()
                    .image_view(view)
                    .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
                let sampler_info =
                    [vk::DescriptorImageInfo::default().sampler(self.default_sampler)];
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
                self.device.update_descriptor_sets(&writes, &[]);
                self.upload_image(
                    image,
                    width,
                    height,
                    &rgba[..expected],
                    vk::ImageLayout::UNDEFINED,
                )?;

                let id = TextureId(self.textures.len() as u32);
                self.textures.push(Texture {
                    image,
                    memory,
                    view,
                    descriptor,
                    width,
                    height,
                    dead: false,
                });
                log::debug!("uploaded texture {width}x{height} as id {}", id.0);
                Ok(id)
            })();
            if result.is_err() && !self.device_lost {
                owner.destroy(&self.device, self.descriptor_pool);
            }
            result
        }
    }

    /// Create a texture that will be filled by the GPU (no upload); used for
    /// the load-slide snapshot.
    pub(super) fn create_target_texture(&mut self, width: u32, height: u32) -> Result<TextureId> {
        unsafe {
            let mut owner = TextureCleanup::new();
            let result = (|| -> Result<TextureId> {
                let image_info = vk::ImageCreateInfo::default()
                    .image_type(vk::ImageType::TYPE_2D)
                    .format(vk::Format::R8G8B8A8_UNORM)
                    .extent(vk::Extent3D {
                        width,
                        height,
                        depth: 1,
                    })
                    .mip_levels(1)
                    .array_layers(1)
                    .samples(vk::SampleCountFlags::TYPE_1)
                    .tiling(vk::ImageTiling::OPTIMAL)
                    .usage(
                        vk::ImageUsageFlags::SAMPLED
                            | vk::ImageUsageFlags::TRANSFER_DST
                            | vk::ImageUsageFlags::TRANSFER_SRC,
                    )
                    .sharing_mode(vk::SharingMode::EXCLUSIVE)
                    .initial_layout(vk::ImageLayout::UNDEFINED);
                let image = self.device.create_image(&image_info, None)?;
                owner.image = image;
                let req = self.device.get_image_memory_requirements(image);
                let mem_props = self
                    .instance
                    .get_physical_device_memory_properties(self.physical);
                let memory = allocate_memory(
                    &self.instance,
                    &self.device,
                    self.physical,
                    &req,
                    &mem_props,
                    vk::MemoryPropertyFlags::DEVICE_LOCAL,
                )?;
                owner.memory = memory;
                self.device.bind_image_memory(image, memory, 0)?;
                let view_info = vk::ImageViewCreateInfo::default()
                    .image(image)
                    .view_type(vk::ImageViewType::TYPE_2D)
                    .format(vk::Format::R8G8B8A8_UNORM)
                    .subresource_range(
                        vk::ImageSubresourceRange::default()
                            .aspect_mask(vk::ImageAspectFlags::COLOR)
                            .base_mip_level(0)
                            .level_count(1)
                            .base_array_layer(0)
                            .layer_count(1),
                    );
                let view = self.device.create_image_view(&view_info, None)?;
                owner.view = view;
                let set_layouts = [self.descriptor_layout];
                let set_info = vk::DescriptorSetAllocateInfo::default()
                    .descriptor_pool(self.descriptor_pool)
                    .set_layouts(&set_layouts);
                let descriptor = self.device.allocate_descriptor_sets(&set_info)?[0];
                owner.descriptor = descriptor;
                let image_info = [vk::DescriptorImageInfo::default()
                    .image_view(view)
                    .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
                let sampler_info =
                    [vk::DescriptorImageInfo::default().sampler(self.default_sampler)];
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
                self.device.update_descriptor_sets(&writes, &[]);
                let id = TextureId(self.textures.len() as u32);
                self.textures.push(Texture {
                    image,
                    memory,
                    view,
                    descriptor,
                    width,
                    height,
                    dead: false,
                });
                Ok(id)
            })();
            if result.is_err() {
                owner.destroy(&self.device, self.descriptor_pool);
            }
            result
        }
    }

    pub(super) unsafe fn upload_image(
        &mut self,
        image: vk::Image,
        width: u32,
        height: u32,
        rgba: &[u8],
        from_layout: vk::ImageLayout,
    ) -> Result<()> {
        let _ = from_layout;
        let size = rgba.len() as u64;
        if size == 0 {
            return Ok(());
        }
        let first_use = !self.uploaded_images.contains(&image);
        if size <= UPLOAD_SLOT_SIZE {
            self.submit_slot_upload(image, width, height, rgba, first_use)?;
        } else {
            self.submit_large_upload(image, width, height, rgba, first_use)?;
        }
        if first_use {
            self.uploaded_images.insert(image);
        }
        Ok(())
    }

    /// Play the selected upload slot: wait its fence if it is still in use,
    /// copy the source into its 2 MiB ring segment and submit immediately so
    /// queue-order guarantees the texture is visible to subsequent frames
    /// (retail 0x1002C830's per-slot upload).
    pub(super) unsafe fn submit_slot_upload(
        &mut self,
        image: vk::Image,
        width: u32,
        height: u32,
        rgba: &[u8],
        first_use: bool,
    ) -> Result<()> {
        if self.upload_slots.is_empty() {
            return Err(anyhow!("upload ring is not initialized"));
        }
        let idx = self.next_upload_slot % self.upload_slots.len();
        self.next_upload_slot = (idx + 1) % self.upload_slots.len();
        let (cb, fence, was_in_flight) = {
            let slot = &self.upload_slots[idx];
            (slot.cb, slot.fence, slot.in_flight)
        };
        if was_in_flight {
            self.device.wait_for_fences(&[fence], true, u64::MAX)?;
            self.upload_slots[idx].in_flight = false;
        }
        self.device.reset_fences(&[fence])?;
        self.device
            .reset_command_buffer(cb, vk::CommandBufferResetFlags::empty())?;
        let offset = idx as u64 * UPLOAD_SLOT_SIZE;
        std::ptr::copy_nonoverlapping(
            rgba.as_ptr(),
            self.upload_buffer.mapped.add(offset as usize),
            rgba.len(),
        );
        let begin = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        self.device.begin_command_buffer(cb, &begin)?;
        record_upload_commands(
            &self.device,
            cb,
            self.upload_buffer.buffer,
            offset,
            width,
            height,
            image,
            first_use,
        )?;
        self.device.end_command_buffer(cb)?;
        let cbs = [cb];
        let submit = vk::SubmitInfo::default().command_buffers(&cbs);
        self.device.queue_submit(self.queue, &[submit], fence)?;
        self.upload_slots[idx].in_flight = true;
        self.ready_images.insert(image);
        Ok(())
    }

    /// Textures larger than one 2 MiB ring slot use temporary staging and a
    /// queue fence wait (retail 0x1002C830 large-texture fallback).
    pub(super) unsafe fn submit_large_upload(
        &mut self,
        image: vk::Image,
        width: u32,
        height: u32,
        rgba: &[u8],
        first_use: bool,
    ) -> Result<()> {
        if self.upload_slots.is_empty() {
            return Err(anyhow!("upload ring is not initialized"));
        }
        let idx = self.next_upload_slot % self.upload_slots.len();
        self.next_upload_slot = (idx + 1) % self.upload_slots.len();
        let (cb, fence, was_in_flight) = {
            let slot = &self.upload_slots[idx];
            (slot.cb, slot.fence, slot.in_flight)
        };
        if was_in_flight {
            self.device.wait_for_fences(&[fence], true, u64::MAX)?;
            self.upload_slots[idx].in_flight = false;
        }
        self.device.reset_fences(&[fence])?;
        self.device
            .reset_command_buffer(cb, vk::CommandBufferResetFlags::empty())?;
        let mem_props = self
            .instance
            .get_physical_device_memory_properties(self.physical);
        let temp = Buffer::new(
            &self.instance,
            &self.device,
            self.physical,
            rgba.len() as u64,
            vk::BufferUsageFlags::TRANSFER_SRC,
            &mem_props,
        )?;
        std::ptr::copy_nonoverlapping(rgba.as_ptr(), temp.mapped, rgba.len());
        let begin = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        let submitted = (|| -> Result<()> {
            self.device.begin_command_buffer(cb, &begin)?;
            record_upload_commands(
                &self.device,
                cb,
                temp.buffer,
                0,
                width,
                height,
                image,
                first_use,
            )?;
            self.device.end_command_buffer(cb)?;
            let cbs = [cb];
            let submit = vk::SubmitInfo::default().command_buffers(&cbs);
            self.device.queue_submit(self.queue, &[submit], fence)?;
            Ok(())
        })();
        if let Err(e) = submitted {
            // Nothing was submitted (or vkQueueSubmit failed), so the buffer
            // is not in use by the GPU.
            temp.destroy(&self.device);
            return Err(e);
        }
        // The GPU may now read `temp`: keep the slot retired until the fence
        // signals.  On a fence error the device is poisoned and `temp` is
        // intentionally leaked rather than freed while in flight.
        self.upload_slots[idx].in_flight = true;
        if let Err(e) = self.device.wait_for_fences(&[fence], true, u64::MAX) {
            self.mark_device_lost("large texture upload wait");
            return Err(e.into());
        }
        self.upload_slots[idx].in_flight = false;
        temp.destroy(&self.device);
        self.ready_images.insert(image);
        Ok(())
    }

    pub fn texture_size(&self, id: TextureId) -> Option<(u32, u32)> {
        self.textures
            .get(id.0 as usize)
            .filter(|t| !t.dead)
            .map(|t| (t.width, t.height))
    }

    /// Replace the pixels of an existing texture (same dimensions).
    pub fn update_texture(
        &mut self,
        id: TextureId,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<()> {
        let (tw, th, image) = {
            let tex = self
                .textures
                .get(id.0 as usize)
                .filter(|t| !t.dead)
                .ok_or_else(|| anyhow!("invalid texture handle"))?;
            (tex.width, tex.height, tex.image)
        };
        if (tw, th) != (width, height) {
            return Err(anyhow!(
                "texture size mismatch: {tw}x{th} vs {width}x{height}"
            ));
        }
        let expected = width as usize * height as usize * 4;
        if rgba.len() < expected {
            return Err(anyhow!("texture data too short"));
        }
        unsafe {
            self.upload_image(
                image,
                width,
                height,
                &rgba[..expected],
                vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
            )?;
        }
        Ok(())
    }

    /// Destroy every texture except the renderer's 1x1 white texture.
    ///
    /// Retail `THRASH_treset` aborts the in-progress frame, destroys all
    /// texture images/views/memory (with a small reuse cache) and recreates a
    /// default 1x1 texture.  The driver-side white texture plays that role
    /// here, so it is kept at index 0 while all other resources are released.
    /// Destroy one THRASH texture (retail 0x100338D0 via THRASH_tfree).
    /// The slot becomes a dead tombstone so TextureId indices stay stable.
    pub fn free_texture(&mut self, id: TextureId) {
        let idx = id.0 as usize;
        let Some(tex) = self.textures.get(idx) else {
            return;
        };
        if tex.dead || id.0 == self.white_texture.0 {
            return;
        }
        let image = tex.image;
        let view = tex.view;
        let memory = tex.memory;
        let descriptor = tex.descriptor;
        let width = tex.width;
        let height = tex.height;
        let cache_used: u64 = self
            .texture_cache
            .iter()
            .map(|t| t.width as u64 * t.height as u64 * 4)
            .sum();
        let cache_bytes = width as u64 * height as u64 * 4;
        let cache_it = self.texture_cache.len() < TEXTURE_CACHE_MAX_ENTRIES
            && cache_used + cache_bytes <= TEXTURE_CACHE_MAX_BYTES;
        unsafe {
            let _ = self.device.device_wait_idle();
            let mut sets = Vec::new();
            self.point_descriptors.retain(|k, v| {
                if *k == id.0 {
                    sets.push(*v);
                    false
                } else {
                    true
                }
            });
            self.repeat_descriptors.retain(|k, v| {
                if k.0 == id.0 {
                    sets.push(*v);
                    false
                } else {
                    true
                }
            });
            if !sets.is_empty() {
                let _ = self
                    .device
                    .free_descriptor_sets(self.descriptor_pool, &sets);
            }
            if !cache_it {
                if descriptor != vk::DescriptorSet::null() {
                    let sets = [descriptor];
                    let _ = self
                        .device
                        .free_descriptor_sets(self.descriptor_pool, &sets);
                }
                self.device.destroy_image_view(view, None);
                self.device.destroy_image(image, None);
                self.device.free_memory(memory, None);
            }
        }
        if cache_it {
            self.texture_cache.push(Texture {
                image,
                memory,
                view,
                descriptor,
                width,
                height,
                dead: false,
            });
            log::debug!("cached texture {width}x{height} for reuse");
        } else {
            self.uploaded_images.remove(&image);
            self.ready_images.remove(&image);
        }
        if let Some(tex) = self.textures.get_mut(idx) {
            tex.dead = true;
            tex.image = vk::Image::null();
            tex.memory = vk::DeviceMemory::null();
            tex.view = vk::ImageView::null();
            tex.descriptor = vk::DescriptorSet::null();
            tex.width = 0;
            tex.height = 0;
        }
        if self.freeze_tex == Some(id) {
            self.freeze_tex = None;
            self.freeze_ready = false;
            self.freeze_request = false;
        }
    }

    pub fn reset_textures(&mut self) {
        unsafe {
            // Make sure no in-flight command buffer still references the
            // images that are about to be destroyed.
            let _ = self.device.device_wait_idle();
        }
        // Point-filter descriptor sets are lazily recreated per texture.
        if !self.point_descriptors.is_empty() {
            let sets: Vec<vk::DescriptorSet> =
                self.point_descriptors.drain().map(|(_, s)| s).collect();
            unsafe {
                let _ = self
                    .device
                    .free_descriptor_sets(self.descriptor_pool, &sets);
            }
        }
        if !self.repeat_descriptors.is_empty() {
            let sets: Vec<vk::DescriptorSet> =
                self.repeat_descriptors.drain().map(|(_, s)| s).collect();
            unsafe {
                let _ = self
                    .device
                    .free_descriptor_sets(self.descriptor_pool, &sets);
            }
        }
        let keep = self.white_texture.0 as usize + 1;
        let mut removed: Vec<Texture> = if self.textures.len() > keep {
            self.textures.drain(keep..).collect()
        } else {
            Vec::new()
        };
        // The load-slide card backdrop is an internal snapshot texture held in
        // `freeze_tex`.  THRASH_treset runs *after* the card frame has been
        // drawn (and before the progress-bar-only frames): destroying the
        // snapshot here made the card vanish and a later progress-only frame
        // become the "best" freeze -> black screen with just the progress bar.
        // Keep the snapshot texture alive across reset_textures (the driver
        // discards it when the next load phase begins).
        let preserved = self.freeze_tex.and_then(|fid| {
            let idx = fid.0 as usize;
            if idx >= keep {
                let pos = idx - keep;
                if pos < removed.len() && !removed[pos].dead {
                    return Some(removed.remove(pos));
                }
            }
            None
        });
        if !removed.is_empty() {
            let descriptors: Vec<vk::DescriptorSet> = removed
                .iter()
                .filter(|t| !t.dead && t.descriptor != vk::DescriptorSet::null())
                .map(|t| t.descriptor)
                .collect();
            unsafe {
                if !descriptors.is_empty() {
                    let _ = self
                        .device
                        .free_descriptor_sets(self.descriptor_pool, &descriptors);
                }
                for t in &removed {
                    if t.dead {
                        continue;
                    }
                    self.device.destroy_image_view(t.view, None);
                    self.device.destroy_image(t.image, None);
                    self.device.free_memory(t.memory, None);
                }
            }
        }
        let cached: Vec<Texture> = self.texture_cache.drain(..).collect();
        if !cached.is_empty() {
            unsafe {
                let descriptors: Vec<vk::DescriptorSet> = cached
                    .iter()
                    .filter(|t| t.descriptor != vk::DescriptorSet::null())
                    .map(|t| t.descriptor)
                    .collect();
                if !descriptors.is_empty() {
                    let _ = self
                        .device
                        .free_descriptor_sets(self.descriptor_pool, &descriptors);
                }
                for t in &cached {
                    self.device.destroy_image_view(t.view, None);
                    self.device.destroy_image(t.image, None);
                    self.device.free_memory(t.memory, None);
                }
            }
        }
        if let Some(tex) = preserved {
            let new_id = TextureId(self.textures.len() as u32);
            self.textures.push(tex);
            self.freeze_tex = Some(new_id);
            // keep freeze_ready / freeze_best / freeze_attempts: the card
            // snapshot remains the best frame captured so far.
        } else {
            // Snapshots of a previous frame must not outlive their texture.
            self.freeze_tex = None;
            self.freeze_ready = false;
            self.freeze_request = false;
            self.freeze_best = 0;
            self.freeze_attempts = 0;
        }
        let alive: std::collections::HashSet<vk::Image> =
            self.textures.iter().map(|t| t.image).collect();
        self.uploaded_images.retain(|img| alive.contains(img));
        self.ready_images.retain(|img| alive.contains(img));
    }

    /// Destroy the env-gated depth probe resources (descriptor set, buffers,
    /// pipeline/layout).  Returns its output path so a swapchain rebuild can
    /// recreate the probe against the new depth/MSAA image views.
    pub(super) fn take_depth_dump(&mut self) -> Option<std::path::PathBuf> {
        let d = self.depth_dump.take()?;
        unsafe {
            self.device.destroy_pipeline(d.pipeline, None);
            self.device.destroy_pipeline_layout(d.layout, None);
            // Destroying the pool also frees its descriptor set.
            self.device.destroy_descriptor_pool(d.pool, None);
            self.device
                .destroy_descriptor_set_layout(d.set_layout, None);
            self.device.destroy_buffer(d.buffer, None);
            self.device.free_memory(d.memory, None);
            self.device.destroy_buffer(d.color_buffer, None);
            self.device.free_memory(d.color_memory, None);
        }
        Some(d.path)
    }

    /// Recreate the depth probe after the swapchain/MSAA targets changed, so
    /// its descriptor set never samples destroyed image views.
    pub(super) fn rebuild_depth_dump(&mut self, path: Option<std::path::PathBuf>) -> Result<()> {
        self.depth_dump_recorded = false;
        self.depth_dump_written = false;
        if let Some(path) = path {
            self.depth_dump = Some(create_depth_dump(
                &self.instance,
                &self.device,
                self.physical,
                self.pipeline_cache,
                self.depth_view,
                self.msaa_color_view,
                path,
            )?);
        }
        Ok(())
    }

    /// Destroy the load-slide snapshot texture and clear all freeze state.
    pub(super) fn discard_freeze_texture(&mut self) {
        if let Some(id) = self.freeze_tex.take() {
            unsafe {
                let _ = self.device.device_wait_idle();
            }
            let idx = id.0 as usize;
            if let Some(t) = self.textures.get_mut(idx) {
                if !t.dead {
                    let image = t.image;
                    unsafe {
                        if t.descriptor != vk::DescriptorSet::null() {
                            let sets = [t.descriptor];
                            let _ = self
                                .device
                                .free_descriptor_sets(self.descriptor_pool, &sets);
                        }
                        self.device.destroy_image_view(t.view, None);
                        self.device.destroy_image(t.image, None);
                        self.device.free_memory(t.memory, None);
                    }
                    t.dead = true;
                    t.descriptor = vk::DescriptorSet::null();
                    self.uploaded_images.remove(&image);
                    self.ready_images.remove(&image);
                }
            }
        }
        self.freeze_ready = false;
        self.freeze_request = false;
        self.freeze_best = 0;
        self.freeze_attempts = 0;
    }

    /// Update a sub-rectangle of an existing texture (`THRASH_tupdaterect`).
    ///
    /// Uses the same 8-slot upload ring as full uploads: no device-wide idle
    /// and no per-call command-pool/staging allocation.  The image layout is
    /// restored to SHADER_READ_ONLY_OPTIMAL before this returns.
    pub fn update_texture_rect(
        &mut self,
        id: TextureId,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<()> {
        let (tw, th, image) = {
            let tex = self
                .textures
                .get(id.0 as usize)
                .filter(|t| !t.dead)
                .ok_or_else(|| anyhow!("invalid texture handle"))?;
            (tex.width, tex.height, tex.image)
        };
        let Some(x_end) = x.checked_add(width) else {
            return Err(anyhow!("texture rect out of bounds"));
        };
        let Some(y_end) = y.checked_add(height) else {
            return Err(anyhow!("texture rect out of bounds"));
        };
        if x_end > tw || y_end > th || width == 0 || height == 0 {
            return Err(anyhow!("texture rect out of bounds"));
        }
        let bytes = (width as u64)
            .checked_mul(height as u64)
            .and_then(|n| n.checked_mul(4))
            .ok_or_else(|| anyhow!("texture rect size overflow"))?;
        if rgba.len() as u64 != bytes {
            return Err(anyhow!("texture rect data size mismatch"));
        }
        unsafe { self.submit_rect_upload(image, x, y, width, height, rgba) }
    }

    /// Queue a rect upload on one of the per-frame upload slots.  A rect
    /// larger than one 2 MiB slot uses the existing temporary-buffer fallback
    /// (still honoring the slot fence); ordinary HUD updates are fully
    /// asynchronous with respect to the main frame.
    pub(super) unsafe fn submit_rect_upload(
        &mut self,
        image: vk::Image,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<()> {
        if self.upload_slots.is_empty() {
            return Err(anyhow!("upload ring is not initialized"));
        }
        let idx = self.next_upload_slot % self.upload_slots.len();
        self.next_upload_slot = (idx + 1) % self.upload_slots.len();
        let (cb, fence, was_in_flight) = {
            let slot = &self.upload_slots[idx];
            (slot.cb, slot.fence, slot.in_flight)
        };
        if was_in_flight {
            self.device.wait_for_fences(&[fence], true, u64::MAX)?;
            self.upload_slots[idx].in_flight = false;
        }
        self.device.reset_fences(&[fence])?;
        self.device
            .reset_command_buffer(cb, vk::CommandBufferResetFlags::empty())?;
        let begin = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        let small = rgba.len() as u64 <= UPLOAD_SLOT_SIZE;
        let offset = idx as u64 * UPLOAD_SLOT_SIZE;
        if small {
            std::ptr::copy_nonoverlapping(
                rgba.as_ptr(),
                self.upload_buffer.mapped.add(offset as usize),
                rgba.len(),
            );
            self.device.begin_command_buffer(cb, &begin)?;
            record_rect_upload_commands(
                &self.device,
                cb,
                self.upload_buffer.buffer,
                offset,
                x,
                y,
                width,
                height,
                image,
            );
            self.device.end_command_buffer(cb)?;
            let cbs = [cb];
            let submit = vk::SubmitInfo::default().command_buffers(&cbs);
            self.device.queue_submit(self.queue, &[submit], fence)?;
            self.upload_slots[idx].in_flight = true;
            self.ready_images.insert(image);
            return Ok(());
        }
        let mem_props = self
            .instance
            .get_physical_device_memory_properties(self.physical);
        let temp = Buffer::new(
            &self.instance,
            &self.device,
            self.physical,
            rgba.len() as u64,
            vk::BufferUsageFlags::TRANSFER_SRC,
            &mem_props,
        )?;
        std::ptr::copy_nonoverlapping(rgba.as_ptr(), temp.mapped, rgba.len());
        let submitted = (|| -> Result<()> {
            self.device.begin_command_buffer(cb, &begin)?;
            record_rect_upload_commands(
                &self.device,
                cb,
                temp.buffer,
                0,
                x,
                y,
                width,
                height,
                image,
            );
            self.device.end_command_buffer(cb)?;
            let cbs = [cb];
            let submit = vk::SubmitInfo::default().command_buffers(&cbs);
            self.device.queue_submit(self.queue, &[submit], fence)?;
            Ok(())
        })();
        if let Err(e) = submitted {
            temp.destroy(&self.device);
            return Err(e);
        }
        self.upload_slots[idx].in_flight = true;
        if let Err(e) = self.device.wait_for_fences(&[fence], true, u64::MAX) {
            self.mark_device_lost("large rect upload wait");
            return Err(e.into());
        }
        self.upload_slots[idx].in_flight = false;
        temp.destroy(&self.device);
        self.ready_images.insert(image);
        Ok(())
    }

    /// Enable/disable copying the presented frame into CPU memory each frame
    /// (needed by `THRASH_readrect`; costs a GPU stall, so opt-in).
    pub fn set_readback(&mut self, enabled: bool) {
        self.readback = enabled;
        if !enabled {
            self.last_frame.clear();
        }
    }

    pub fn last_frame_rgba(&self) -> Option<(&[u8], u32, u32)> {
        if self.last_frame.is_empty() {
            None
        } else {
            Some((
                &self.last_frame,
                self.last_frame_size.0,
                self.last_frame_size.1,
            ))
        }
    }

    /// Read the persistent frame copy back into a tightly packed B8G8R8A8
    /// buffer.  This mirrors retail 0x100373C0 (copy persistent image to
    /// host-visible staging, wait idle, convert to the requested 32-bit
    /// layout) but samples the whole image; the caller maps the logical rect.
    pub fn read_frame_bgra(&mut self) -> Option<(Vec<u8>, u32, u32)> {
        let extent = self.frame_copy_extent;
        self.read_frame_region_bgra(0, 0, extent.width, extent.height)
    }

    /// Read a sub-rectangle of the persistent frame-copy image as tightly
    /// packed BGRA.  Used by the 2x2 compatibility readrect path so it does
    /// not stage/copy the full surface for four pixels.
    pub fn read_frame_region_bgra(
        &mut self,
        rx: u32,
        ry: u32,
        rw: u32,
        rh: u32,
    ) -> Option<(Vec<u8>, u32, u32)> {
        let image = self.frame_copy_image?;
        let extent = self.frame_copy_extent;
        if extent.width == 0
            || extent.height == 0
            || rw == 0
            || rh == 0
            || rx > extent.width
            || ry > extent.height
            || rw > extent.width - rx
            || rh > extent.height - ry
            || !self.swapchain_transfer_src
            || self.frame_copy_layout != vk::ImageLayout::TRANSFER_SRC_OPTIMAL
        {
            return None;
        }
        let format = self.frame_copy_format;
        let bgra = matches!(
            format,
            vk::Format::B8G8R8A8_UNORM | vk::Format::B8G8R8A8_SRGB
        );
        let rgba = matches!(
            format,
            vk::Format::R8G8B8A8_UNORM | vk::Format::R8G8B8A8_SRGB
        );
        if !bgra && !rgba {
            return None;
        }
        unsafe {
            self.device.device_wait_idle().ok()?;
            let bytes = rw as u64 * rh as u64 * 4;
            let staging = self
                .device
                .create_buffer(
                    &vk::BufferCreateInfo::default()
                        .size(bytes)
                        .usage(vk::BufferUsageFlags::TRANSFER_DST)
                        .sharing_mode(vk::SharingMode::EXCLUSIVE),
                    None,
                )
                .ok()?;
            let req = self.device.get_buffer_memory_requirements(staging);
            let props = self
                .instance
                .get_physical_device_memory_properties(self.physical);
            let memory = match allocate_memory(
                &self.instance,
                &self.device,
                self.physical,
                &req,
                &props,
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
            ) {
                Ok(m) => m,
                Err(_) => {
                    self.device.destroy_buffer(staging, None);
                    return None;
                }
            };
            if self.device.bind_buffer_memory(staging, memory, 0).is_err() {
                self.device.destroy_buffer(staging, None);
                self.device.free_memory(memory, None);
                return None;
            }
            let cb = match self.device.allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default()
                    .command_pool(self.command_pool)
                    .level(vk::CommandBufferLevel::PRIMARY)
                    .command_buffer_count(1),
            ) {
                Ok(v) => v[0],
                Err(_) => {
                    self.device.destroy_buffer(staging, None);
                    self.device.free_memory(memory, None);
                    return None;
                }
            };
            let ok = (|| -> Option<()> {
                self.device
                    .begin_command_buffer(
                        cb,
                        &vk::CommandBufferBeginInfo::default()
                            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
                    )
                    .ok()?;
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
                    .image_offset(vk::Offset3D {
                        x: rx as i32,
                        y: ry as i32,
                        z: 0,
                    })
                    .image_extent(vk::Extent3D {
                        width: rw,
                        height: rh,
                        depth: 1,
                    });
                self.device.cmd_copy_image_to_buffer(
                    cb,
                    image,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    staging,
                    &[region],
                );
                self.device.end_command_buffer(cb).ok()?;
                let cbs = [cb];
                self.device
                    .queue_submit(
                        self.queue,
                        &[vk::SubmitInfo::default().command_buffers(&cbs)],
                        vk::Fence::null(),
                    )
                    .ok()?;
                self.device.queue_wait_idle(self.queue).ok()?;
                Some(())
            })();
            let result = if ok.is_some() {
                let mapped = self
                    .device
                    .map_memory(memory, 0, bytes, vk::MemoryMapFlags::empty());
                match mapped {
                    Ok(ptr) => {
                        let mut out = vec![0u8; bytes as usize];
                        std::ptr::copy_nonoverlapping(
                            ptr as *const u8,
                            out.as_mut_ptr(),
                            bytes as usize,
                        );
                        let _ = self.device.unmap_memory(memory);
                        if rgba {
                            for px in out.chunks_exact_mut(4) {
                                px.swap(0, 2);
                            }
                        }
                        Some((out, rw, rh))
                    }
                    Err(_) => None,
                }
            } else {
                None
            };
            self.device.free_command_buffers(self.command_pool, &[cb]);
            self.device.destroy_buffer(staging, None);
            self.device.free_memory(memory, None);
            result
        }
    }
}
