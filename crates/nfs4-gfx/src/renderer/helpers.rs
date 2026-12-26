use super::*;

pub(super) fn choose_extent(caps: &vk::SurfaceCapabilitiesKHR, w: u32, h: u32) -> vk::Extent2D {
    if caps.current_extent.width != u32::MAX {
        caps.current_extent
    } else {
        vk::Extent2D {
            width: w.clamp(caps.min_image_extent.width, caps.max_image_extent.width),
            height: h.clamp(caps.min_image_extent.height, caps.max_image_extent.height),
        }
    }
}

pub(super) fn create_swapchain(
    swapchain_fn: &ash::khr::swapchain::Device,
    caps: &vk::SurfaceCapabilitiesKHR,
    surface: vk::SurfaceKHR,
    min_image_count: u32,
    format: vk::Format,
    present_mode: vk::PresentModeKHR,
    extent: vk::Extent2D,
    fse_hwnd: isize,
) -> Result<(vk::SwapchainKHR, Vec<vk::Image>)> {
    // Retail 0x100249E0 requests COLOR_ATTACHMENT plus TRANSFER_SRC/DST only
    // when the surface advertises them (and logs "[READRECT] swapchain
    // transfer-source support=%u; loading transfer-dest support=%u").
    let mut usage = vk::ImageUsageFlags::COLOR_ATTACHMENT;
    if caps
        .supported_usage_flags
        .contains(vk::ImageUsageFlags::TRANSFER_SRC)
    {
        usage |= vk::ImageUsageFlags::TRANSFER_SRC;
    }
    if caps
        .supported_usage_flags
        .contains(vk::ImageUsageFlags::TRANSFER_DST)
    {
        usage |= vk::ImageUsageFlags::TRANSFER_DST;
    }
    // The FSE pNext chain below is Windows-only; elsewhere `info` stays read-only.
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut info = vk::SwapchainCreateInfoKHR::default()
        .surface(surface)
        .min_image_count(min_image_count)
        .image_format(format)
        .image_color_space(vk::ColorSpaceKHR::SRGB_NONLINEAR)
        .image_extent(extent)
        .image_array_layers(1)
        .image_usage(usage)
        .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
        .pre_transform(caps.current_transform)
        .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
        .present_mode(present_mode)
        .clipped(true)
        .old_swapchain(vk::SwapchainKHR::null());
    #[cfg(windows)]
    if fse_hwnd != 0 {
        let hmonitor = unsafe { MonitorFromWindow(fse_hwnd, 2) };
        if hmonitor != 0 {
            let win32_info =
                vk::SurfaceFullScreenExclusiveWin32InfoEXT::default().hmonitor(hmonitor);
            let mut fse_info = vk::SurfaceFullScreenExclusiveInfoEXT::default()
                .full_screen_exclusive(vk::FullScreenExclusiveEXT::ALLOWED);
            fse_info.p_next = &win32_info as *const _ as *mut std::ffi::c_void;
            info.p_next = &fse_info as *const _ as *const std::ffi::c_void;
            let swapchain = unsafe { swapchain_fn.create_swapchain(&info, None)? };
            let images = unsafe { swapchain_fn.get_swapchain_images(swapchain)? };
            return Ok((swapchain, images));
        }
    }
    let _ = fse_hwnd;
    let swapchain = unsafe { swapchain_fn.create_swapchain(&info, None)? };
    let images = unsafe { swapchain_fn.get_swapchain_images(swapchain)? };
    Ok((swapchain, images))
}

pub(super) fn create_image_views(
    device: &ash::Device,
    images: &[vk::Image],
    format: vk::Format,
) -> Result<Vec<vk::ImageView>> {
    images
        .iter()
        .map(|&image| unsafe {
            let info = vk::ImageViewCreateInfo::default()
                .image(image)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(format)
                .subresource_range(
                    vk::ImageSubresourceRange::default()
                        .aspect_mask(vk::ImageAspectFlags::COLOR)
                        .base_mip_level(0)
                        .level_count(1)
                        .base_array_layer(0)
                        .layer_count(1),
                );
            device.create_image_view(&info, None).map_err(Into::into)
        })
        .collect()
}

/// Highest MSAA the device supports at or below the retail `AntiAliasing`
/// setting (default 4x).  Retail 0x1002CF10 picks the requested level if the
/// device supports it, otherwise the next lower level.
pub(super) fn pick_sample_count(
    instance: &ash::Instance,
    physical: vk::PhysicalDevice,
) -> vk::SampleCountFlags {
    let props = unsafe { instance.get_physical_device_properties(physical) };
    let counts =
        props.limits.framebuffer_color_sample_counts & props.limits.framebuffer_depth_sample_counts;
    let requested = MSAA_REQUEST.load(std::sync::atomic::Ordering::Relaxed);
    for c in [
        vk::SampleCountFlags::TYPE_8,
        vk::SampleCountFlags::TYPE_4,
        vk::SampleCountFlags::TYPE_2,
    ] {
        if requested >= c.as_raw() && counts.contains(c) {
            return c;
        }
    }
    vk::SampleCountFlags::TYPE_1
}

pub(super) fn pick_depth_format(
    instance: &ash::Instance,
    physical: vk::PhysicalDevice,
) -> vk::Format {
    let candidates = [
        vk::Format::D32_SFLOAT,
        vk::Format::D24_UNORM_S8_UINT,
        vk::Format::D16_UNORM,
    ];
    for f in candidates {
        let props = unsafe { instance.get_physical_device_format_properties(physical, f) };
        if props
            .optimal_tiling_features
            .contains(vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT)
        {
            return f;
        }
    }
    vk::Format::D32_SFLOAT
}

pub(super) fn create_depth(
    instance: &ash::Instance,
    device: &ash::Device,
    physical: vk::PhysicalDevice,
    extent: vk::Extent2D,
    format: vk::Format,
    samples: vk::SampleCountFlags,
) -> Result<(vk::Image, vk::DeviceMemory, vk::ImageView)> {
    unsafe {
        let info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(format)
            .extent(vk::Extent3D {
                width: extent.width.max(1),
                height: extent.height.max(1),
                depth: 1,
            })
            .mip_levels(1)
            .array_layers(1)
            .samples(samples)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(if depth_dump_enabled_for(samples) {
                vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT | vk::ImageUsageFlags::SAMPLED
            } else {
                vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT
            })
            .sharing_mode(vk::SharingMode::EXCLUSIVE);
        let image = device.create_image(&info, None).map_err(|e| {
            log::error!("[VULKAN] Failed to create depth image!");
            e
        })?;
        let req = device.get_image_memory_requirements(image);
        let props = instance.get_physical_device_memory_properties(physical);
        let memory = allocate_memory(
            instance,
            device,
            physical,
            &req,
            &props,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        )
        .map_err(|e| {
            log::error!("[VULKAN] Failed to allocate depth image memory!");
            e
        })?;
        device.bind_image_memory(image, memory, 0).map_err(|e| {
            log::error!("[VULKAN] Failed to allocate depth image memory!");
            e
        })?;
        let view_info = vk::ImageViewCreateInfo::default()
            .image(image)
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(format)
            .subresource_range(
                vk::ImageSubresourceRange::default()
                    .aspect_mask(vk::ImageAspectFlags::DEPTH)
                    .base_mip_level(0)
                    .level_count(1)
                    .base_array_layer(0)
                    .layer_count(1),
            );
        let view = device.create_image_view(&view_info, None).map_err(|e| {
            log::error!("[VULKAN] Failed to create depth image view!");
            e
        })?;
        Ok((image, memory, view))
    }
}

pub(super) fn create_color_target(
    instance: &ash::Instance,
    device: &ash::Device,
    physical: vk::PhysicalDevice,
    extent: vk::Extent2D,
    format: vk::Format,
    samples: vk::SampleCountFlags,
) -> Result<(vk::Image, vk::DeviceMemory, vk::ImageView)> {
    unsafe {
        let info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(format)
            .extent(vk::Extent3D {
                width: extent.width.max(1),
                height: extent.height.max(1),
                depth: 1,
            })
            .mip_levels(1)
            .array_layers(1)
            .samples(samples)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(if depth_dump_enabled_for(samples) {
                vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::SAMPLED
            } else {
                vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::TRANSIENT_ATTACHMENT
            })
            .sharing_mode(vk::SharingMode::EXCLUSIVE);
        let image = device.create_image(&info, None).map_err(|e| {
            log::error!("[QUALITY] Failed to create MSAA colour image.");
            e
        })?;
        let req = device.get_image_memory_requirements(image);
        let props = instance.get_physical_device_memory_properties(physical);
        let memory = allocate_memory(
            instance,
            device,
            physical,
            &req,
            &props,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        )
        .map_err(|e| {
            log::error!("[QUALITY] Failed to allocate MSAA colour image memory.");
            e
        })?;
        device.bind_image_memory(image, memory, 0).map_err(|e| {
            log::error!("[QUALITY] Failed to allocate MSAA colour image memory.");
            e
        })?;
        let view_info = vk::ImageViewCreateInfo::default()
            .image(image)
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(format)
            .subresource_range(
                vk::ImageSubresourceRange::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .base_mip_level(0)
                    .level_count(1)
                    .base_array_layer(0)
                    .layer_count(1),
            );
        let view = device.create_image_view(&view_info, None).map_err(|e| {
            log::error!("[QUALITY] Failed to create MSAA colour image view.");
            e
        })?;
        Ok((image, memory, view))
    }
}

pub(super) fn create_frame_copy(
    instance: &ash::Instance,
    device: &ash::Device,
    physical: vk::PhysicalDevice,
    extent: vk::Extent2D,
    format: vk::Format,
) -> Result<(vk::Image, vk::DeviceMemory)> {
    unsafe {
        let info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(format)
            .extent(vk::Extent3D {
                width: extent.width.max(1),
                height: extent.height.max(1),
                depth: 1,
            })
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(vk::ImageUsageFlags::TRANSFER_SRC | vk::ImageUsageFlags::TRANSFER_DST)
            .sharing_mode(vk::SharingMode::EXCLUSIVE)
            .initial_layout(vk::ImageLayout::UNDEFINED);
        let image = device.create_image(&info, None)?;
        let req = device.get_image_memory_requirements(image);
        let props = instance.get_physical_device_memory_properties(physical);
        let memory = allocate_memory(
            instance,
            device,
            physical,
            &req,
            &props,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        )?;
        if let Err(e) = device.bind_image_memory(image, memory, 0) {
            device.destroy_image(image, None);
            device.free_memory(memory, None);
            return Err(e.into());
        }
        Ok((image, memory))
    }
}

pub(super) unsafe fn transition_frame_copy(
    device: &ash::Device,
    cb: vk::CommandBuffer,
    image: vk::Image,
    from: vk::ImageLayout,
    to: vk::ImageLayout,
    range: vk::ImageSubresourceRange,
) {
    let src_access = if from == vk::ImageLayout::UNDEFINED {
        vk::AccessFlags::empty()
    } else {
        vk::AccessFlags::TRANSFER_WRITE | vk::AccessFlags::TRANSFER_READ
    };
    let barrier = vk::ImageMemoryBarrier::default()
        .old_layout(from)
        .new_layout(to)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(range)
        .src_access_mask(src_access)
        .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE);
    device.cmd_pipeline_barrier(
        cb,
        vk::PipelineStageFlags::TRANSFER,
        vk::PipelineStageFlags::TRANSFER,
        vk::DependencyFlags::empty(),
        &[],
        &[],
        &[barrier],
    );
}

/// Round 736: build the compute probe that reads every sample of the 8x MSAA
/// depth attachment via `textureLoad` (a plain image->buffer copy is illegal
/// for multisampled images, which is what made the R735 readback garbage).
pub(super) fn create_depth_dump(
    instance: &ash::Instance,
    device: &ash::Device,
    physical: vk::PhysicalDevice,
    pipeline_cache: vk::PipelineCache,
    depth_view: vk::ImageView,
    color_view: vk::ImageView,
    path: std::path::PathBuf,
) -> Result<DepthDump> {
    let spv = read_spv(include_bytes!(concat!(env!("OUT_DIR"), "/depth_dump.spv")))?;
    unsafe {
        let mut cleanup = DepthDumpCleanup::new();
        let result = (|| -> Result<DepthDump> {
            let bindings = [
                vk::DescriptorSetLayoutBinding::default()
                    .binding(0)
                    .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                    .descriptor_count(1)
                    .stage_flags(vk::ShaderStageFlags::COMPUTE),
                vk::DescriptorSetLayoutBinding::default()
                    .binding(1)
                    .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                    .descriptor_count(1)
                    .stage_flags(vk::ShaderStageFlags::COMPUTE),
                vk::DescriptorSetLayoutBinding::default()
                    .binding(2)
                    .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                    .descriptor_count(1)
                    .stage_flags(vk::ShaderStageFlags::COMPUTE),
                vk::DescriptorSetLayoutBinding::default()
                    .binding(3)
                    .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                    .descriptor_count(1)
                    .stage_flags(vk::ShaderStageFlags::COMPUTE),
            ];
            let set_layout = device.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings),
                None,
            )?;
            cleanup.set_layout = set_layout;
            let layout = device.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default().set_layouts(&[set_layout]),
                None,
            )?;
            cleanup.layout = layout;
            let module = device
                .create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&spv), None)?;
            let stage = vk::PipelineShaderStageCreateInfo::default()
                .stage(vk::ShaderStageFlags::COMPUTE)
                .module(module)
                .name(c"main");
            let info = vk::ComputePipelineCreateInfo::default()
                .stage(stage)
                .layout(layout);
            let pipeline = match device.create_compute_pipelines(pipeline_cache, &[info], None) {
                Ok(p) => p[0],
                Err((_, e)) => {
                    device.destroy_shader_module(module, None);
                    return Err(e.into());
                }
            };
            device.destroy_shader_module(module, None);
            cleanup.pipeline = pipeline;
            let pool_sizes = [
                vk::DescriptorPoolSize::default()
                    .ty(vk::DescriptorType::SAMPLED_IMAGE)
                    .descriptor_count(2),
                vk::DescriptorPoolSize::default()
                    .ty(vk::DescriptorType::STORAGE_BUFFER)
                    .descriptor_count(2),
            ];
            let pool = device.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default()
                    .pool_sizes(&pool_sizes)
                    .max_sets(1),
                None,
            )?;
            cleanup.pool = pool;
            let set = device.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default()
                    .descriptor_pool(pool)
                    .set_layouts(&[set_layout]),
            )?[0];
            let bytes = (DEPTH_DUMP_W * DEPTH_DUMP_H * 8 * 4) as u64;
            let buffer = device.create_buffer(
                &vk::BufferCreateInfo::default()
                    .size(bytes)
                    .usage(vk::BufferUsageFlags::STORAGE_BUFFER)
                    .sharing_mode(vk::SharingMode::EXCLUSIVE),
                None,
            )?;
            cleanup.buffer = buffer;
            let req = device.get_buffer_memory_requirements(buffer);
            let props = instance.get_physical_device_memory_properties(physical);
            let memory = allocate_memory(
                instance,
                device,
                physical,
                &req,
                &props,
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
            )?;
            cleanup.memory = memory;
            device.bind_buffer_memory(buffer, memory, 0)?;
            let color_bytes = (DEPTH_DUMP_W * DEPTH_DUMP_H * 8 * 16) as u64;
            let color_buffer = device.create_buffer(
                &vk::BufferCreateInfo::default()
                    .size(color_bytes)
                    .usage(vk::BufferUsageFlags::STORAGE_BUFFER)
                    .sharing_mode(vk::SharingMode::EXCLUSIVE),
                None,
            )?;
            cleanup.color_buffer = color_buffer;
            let creq = device.get_buffer_memory_requirements(color_buffer);
            let color_memory = allocate_memory(
                instance,
                device,
                physical,
                &creq,
                &props,
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
            )?;
            cleanup.color_memory = color_memory;
            device.bind_buffer_memory(color_buffer, color_memory, 0)?;
            let depth_info = [vk::DescriptorImageInfo::default()
                .image_view(depth_view)
                .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
            let color_info = [vk::DescriptorImageInfo::default()
                .image_view(color_view)
                .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
            let buffer_info = [vk::DescriptorBufferInfo::default()
                .buffer(buffer)
                .offset(0)
                .range(bytes)];
            let color_buffer_info = [vk::DescriptorBufferInfo::default()
                .buffer(color_buffer)
                .offset(0)
                .range(color_bytes)];
            let writes = [
                vk::WriteDescriptorSet::default()
                    .dst_set(set)
                    .dst_binding(0)
                    .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                    .image_info(&depth_info),
                vk::WriteDescriptorSet::default()
                    .dst_set(set)
                    .dst_binding(1)
                    .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                    .buffer_info(&buffer_info),
                vk::WriteDescriptorSet::default()
                    .dst_set(set)
                    .dst_binding(2)
                    .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                    .image_info(&color_info),
                vk::WriteDescriptorSet::default()
                    .dst_set(set)
                    .dst_binding(3)
                    .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                    .buffer_info(&color_buffer_info),
            ];
            device.update_descriptor_sets(&writes, &[]);
            Ok(DepthDump {
                pipeline,
                layout,
                set_layout,
                pool,
                set,
                buffer,
                memory,
                bytes,
                color_buffer,
                color_memory,
                color_bytes,
                path,
            })
        })();
        if result.is_err() {
            cleanup.destroy(device);
        }
        result
    }
}

pub(super) fn create_render_pass(
    device: &ash::Device,
    color_format: vk::Format,
    depth_format: vk::Format,
    samples: vk::SampleCountFlags,
) -> Result<vk::RenderPass> {
    let attachments = [
        // 0: multisampled colour, resolved into attachment 2
        vk::AttachmentDescription::default()
            .format(color_format)
            .samples(samples)
            // Contents are preserved; the driver clears explicitly when the
            // game asks for it (the load slide draws sparsely on purpose and
            // expects the previous frame to stay on screen).
            .load_op(vk::AttachmentLoadOp::LOAD)
            .store_op(if depth_dump_enabled_for(samples) {
                vk::AttachmentStoreOp::STORE
            } else {
                vk::AttachmentStoreOp::DONT_CARE
            })
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .final_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL),
        // 1: multisampled depth
        vk::AttachmentDescription::default()
            .format(depth_format)
            .samples(samples)
            .load_op(vk::AttachmentLoadOp::LOAD)
            .store_op(if depth_dump_enabled_for(samples) {
                vk::AttachmentStoreOp::STORE
            } else {
                vk::AttachmentStoreOp::DONT_CARE
            })
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .final_layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL),
        // 2: swapchain resolve target
        vk::AttachmentDescription::default()
            .format(color_format)
            .samples(vk::SampleCountFlags::TYPE_1)
            .load_op(vk::AttachmentLoadOp::DONT_CARE)
            .store_op(vk::AttachmentStoreOp::STORE)
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            // The composite pass (retail 0x1002E210) loads this attachment and
            // performs the final transition to PRESENT_SRC_KHR.
            .final_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL),
    ];
    let color_ref = [vk::AttachmentReference::default()
        .attachment(0)
        .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
    let resolve_ref = [vk::AttachmentReference::default()
        .attachment(2)
        .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
    let depth_ref = [vk::AttachmentReference::default()
        .attachment(1)
        .layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL)];
    let subpass = [vk::SubpassDescription::default()
        .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
        .color_attachments(&color_ref)
        .resolve_attachments(&resolve_ref)
        .depth_stencil_attachment(&depth_ref[0])];
    let dependency = [vk::SubpassDependency::default()
        .src_subpass(vk::SUBPASS_EXTERNAL)
        .dst_subpass(0)
        .src_stage_mask(
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT
                | vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS,
        )
        .dst_stage_mask(
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT
                | vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS,
        )
        .src_access_mask(vk::AccessFlags::empty())
        .dst_access_mask(
            vk::AccessFlags::COLOR_ATTACHMENT_WRITE
                | vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE,
        )];
    let info = vk::RenderPassCreateInfo::default()
        .attachments(&attachments)
        .subpasses(&subpass)
        .dependencies(&dependency);
    Ok(unsafe { device.create_render_pass(&info, None)? })
}

pub(super) fn create_framebuffers(
    device: &ash::Device,
    render_pass: &vk::RenderPass,
    views: &[vk::ImageView],
    msaa_view: vk::ImageView,
    depth_view: vk::ImageView,
    extent: vk::Extent2D,
) -> Result<Vec<vk::Framebuffer>> {
    views
        .iter()
        .map(|&view| unsafe {
            let attachments = [msaa_view, depth_view, view];
            let info = vk::FramebufferCreateInfo::default()
                .render_pass(*render_pass)
                .attachments(&attachments)
                .width(extent.width.max(1))
                .height(extent.height.max(1))
                .layers(1);
            device.create_framebuffer(&info, None).map_err(Into::into)
        })
        .collect()
}

/// Retail 0x1002E030(0/1): overlay layer render pass (single color attachment,
/// no depth/MSAA).  `load == false` clears and starts from UNDEFINED;
/// `load == true` preserves the layer content from a previous pass in the same
/// frame.  Both end in SHADER_READ_ONLY_OPTIMAL for the composite pass.
pub(super) fn create_overlay_layer_render_pass(
    device: &ash::Device,
    color_format: vk::Format,
    load: bool,
) -> Result<vk::RenderPass> {
    let attachments = [vk::AttachmentDescription::default()
        .format(color_format)
        .samples(vk::SampleCountFlags::TYPE_1)
        .load_op(if load {
            vk::AttachmentLoadOp::LOAD
        } else {
            vk::AttachmentLoadOp::CLEAR
        })
        .store_op(vk::AttachmentStoreOp::STORE)
        .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
        .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
        .initial_layout(if load {
            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL
        } else {
            vk::ImageLayout::UNDEFINED
        })
        .final_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
    let color_ref = [vk::AttachmentReference::default()
        .attachment(0)
        .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
    let subpass = [vk::SubpassDescription::default()
        .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
        .color_attachments(&color_ref)];
    let deps = [
        vk::SubpassDependency::default()
            .src_subpass(vk::SUBPASS_EXTERNAL)
            .dst_subpass(0)
            .src_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
            .dst_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
            .src_access_mask(vk::AccessFlags::empty())
            .dst_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE),
        vk::SubpassDependency::default()
            .src_subpass(0)
            .dst_subpass(vk::SUBPASS_EXTERNAL)
            .src_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
            .dst_stage_mask(vk::PipelineStageFlags::FRAGMENT_SHADER)
            .src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)
            .dst_access_mask(vk::AccessFlags::SHADER_READ),
    ];
    let info = vk::RenderPassCreateInfo::default()
        .attachments(&attachments)
        .subpasses(&subpass)
        .dependencies(&deps);
    Ok(unsafe { device.create_render_pass(&info, None)? })
}

/// Retail 0x1002E210: composite render pass (single swapchain color
/// attachment, loadOp=LOAD, finalLayout=PRESENT_SRC_KHR).
pub(super) fn create_overlay_composite_render_pass(
    device: &ash::Device,
    color_format: vk::Format,
) -> Result<vk::RenderPass> {
    let attachments = [vk::AttachmentDescription::default()
        .format(color_format)
        .samples(vk::SampleCountFlags::TYPE_1)
        .load_op(vk::AttachmentLoadOp::LOAD)
        .store_op(vk::AttachmentStoreOp::STORE)
        .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
        .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
        .initial_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
        .final_layout(vk::ImageLayout::PRESENT_SRC_KHR)];
    let color_ref = [vk::AttachmentReference::default()
        .attachment(0)
        .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
    let subpass = [vk::SubpassDescription::default()
        .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
        .color_attachments(&color_ref)];
    let dependency = [vk::SubpassDependency::default()
        .src_subpass(vk::SUBPASS_EXTERNAL)
        .dst_subpass(0)
        .src_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
        .dst_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
        .src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)
        .dst_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)];
    let info = vk::RenderPassCreateInfo::default()
        .attachments(&attachments)
        .subpasses(&subpass)
        .dependencies(&dependency);
    Ok(unsafe { device.create_render_pass(&info, None)? })
}

/// Overlay/composite descriptor layout: binding 0 sampled image, binding 1
/// sampler (equivalent to retail 0x1002F550's per-layer descriptor set).
pub(super) fn create_overlay_descriptor_layout(
    device: &ash::Device,
) -> Result<vk::DescriptorSetLayout> {
    let bindings = [
        vk::DescriptorSetLayoutBinding::default()
            .binding(0)
            .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::FRAGMENT),
        vk::DescriptorSetLayoutBinding::default()
            .binding(1)
            .descriptor_type(vk::DescriptorType::SAMPLER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::FRAGMENT),
    ];
    let info = vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings);
    Ok(unsafe { device.create_descriptor_set_layout(&info, None)? })
}

pub(super) fn create_overlay_descriptor_pool(device: &ash::Device) -> Result<vk::DescriptorPool> {
    let sizes = [
        vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::SAMPLED_IMAGE)
            .descriptor_count(4),
        vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::SAMPLER)
            .descriptor_count(4),
    ];
    let info = vk::DescriptorPoolCreateInfo::default()
        .pool_sizes(&sizes)
        .max_sets(4)
        .flags(vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET);
    Ok(unsafe { device.create_descriptor_pool(&info, None)? })
}

/// Linear clamp sampler for sampling the completed overlay layer in the
/// composite pass (the layer and swapchain extents match, so screen pixels map
/// 1:1 to texel centres).
pub(super) fn create_overlay_sampler(device: &ash::Device) -> Result<vk::Sampler> {
    let info = vk::SamplerCreateInfo::default()
        .mag_filter(vk::Filter::LINEAR)
        .min_filter(vk::Filter::LINEAR)
        .mipmap_mode(vk::SamplerMipmapMode::NEAREST)
        .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
        .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
        .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE)
        .max_lod(0.0);
    Ok(unsafe { device.create_sampler(&info, None)? })
}

/// Full-screen composite pipeline (retail 0x1002A3A0 / 0x1002A1F0 uses the
/// dedicated `qword_110D8008` pipeline).  Vertex buffers are not needed:
/// `overlay_composite.wgsl` generates 6 vertices from `gl_VertexIndex`.
///
/// Blend: retail 0x1002F820 composite pipeline uses
/// `VkPipelineColorBlendAttachmentState` at `v119` with `blendEnable=1` and
/// `xmmword_1007D940 = {1, 7, 0, 1}` plus `HIDWORD(v119[2])=7` and
/// `alphaBlendOp=0`: colour `ONE / ONE_MINUS_SRC_ALPHA`, alpha
/// `ONE / ONE_MINUS_SRC_ALPHA`.  Layer targets accumulate premultiplied
/// colour (standard alpha blend into transparent black), matching retail.
pub(super) fn create_overlay_composite_pipeline(
    device: &ash::Device,
    pipeline_cache: vk::PipelineCache,
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
    spirv: &[u32],
) -> Result<vk::Pipeline> {
    unsafe {
        let vert = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(create_shader_module(device, spirv)?)
            .name(c"vs_main");
        let frag = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(create_shader_module(device, spirv)?)
            .name(c"fs_main");
        let stages = [vert, frag];
        let vertex_input = vk::PipelineVertexInputStateCreateInfo::default();
        let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
            .topology(vk::PrimitiveTopology::TRIANGLE_LIST)
            .primitive_restart_enable(false);
        let viewport_state = vk::PipelineViewportStateCreateInfo::default()
            .viewport_count(1)
            .scissor_count(1);
        let raster = vk::PipelineRasterizationStateCreateInfo::default()
            .depth_clamp_enable(false)
            .rasterizer_discard_enable(false)
            .polygon_mode(vk::PolygonMode::FILL)
            .cull_mode(vk::CullModeFlags::NONE)
            .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
            .depth_bias_enable(false)
            .line_width(1.0);
        let multisample = vk::PipelineMultisampleStateCreateInfo::default()
            .sample_shading_enable(false)
            .rasterization_samples(vk::SampleCountFlags::TYPE_1);
        let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
            .depth_test_enable(false)
            .depth_write_enable(false)
            .depth_compare_op(vk::CompareOp::ALWAYS)
            .depth_bounds_test_enable(false)
            .stencil_test_enable(false);
        let blend = [vk::PipelineColorBlendAttachmentState::default()
            .color_write_mask(vk::ColorComponentFlags::RGBA)
            .blend_enable(true)
            .src_color_blend_factor(vk::BlendFactor::ONE)
            .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
            .color_blend_op(vk::BlendOp::ADD)
            .src_alpha_blend_factor(vk::BlendFactor::ONE)
            .dst_alpha_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
            .alpha_blend_op(vk::BlendOp::ADD)];
        let color_blend = vk::PipelineColorBlendStateCreateInfo::default().attachments(&blend);
        let dynamic_states = [
            vk::DynamicState::DEPTH_BIAS,
            vk::DynamicState::VIEWPORT,
            vk::DynamicState::SCISSOR,
        ];
        let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);
        let info = vk::GraphicsPipelineCreateInfo::default()
            .stages(&stages)
            .vertex_input_state(&vertex_input)
            .input_assembly_state(&input_assembly)
            .viewport_state(&viewport_state)
            .rasterization_state(&raster)
            .multisample_state(&multisample)
            .depth_stencil_state(&depth_stencil)
            .color_blend_state(&color_blend)
            .dynamic_state(&dynamic)
            .layout(layout)
            .render_pass(render_pass)
            .subpass(0);
        let res = device.create_graphics_pipelines(pipeline_cache, &[info], None);
        device.destroy_shader_module(vert.module, None);
        device.destroy_shader_module(frag.module, None);
        res.map(|p| p[0])
            .map_err(|(_, e)| anyhow!("create overlay composite pipeline: {e}"))
    }
}

/// Depthless pipelines for rendering HUD geometry into an overlay layer render
/// pass (retail 0x1002D80E0 table: cull 0..2 x blend 0..4 = 15 entries; when
/// byte_110CF76E is active 0x100346D0 ignores depth/Z state).
pub(super) fn create_overlay_pipelines(
    device: &ash::Device,
    pipeline_cache: vk::PipelineCache,
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
    spirv: &[u32],
) -> Result<std::collections::HashMap<crate::thrash::ViewStateKey, vk::Pipeline>> {
    use crate::thrash::ViewStateKey;
    unsafe {
        let vert = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(create_shader_module(device, spirv)?)
            .name(c"vs_main");
        let frag = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(create_shader_module(device, spirv)?)
            .name(c"fs_main");
        let stages = [vert, frag];
        let binding = [vk::VertexInputBindingDescription::default()
            .binding(0)
            .stride(size_of::<Rvx>() as u32)
            .input_rate(vk::VertexInputRate::VERTEX)];
        let attributes = [
            vk::VertexInputAttributeDescription::default()
                .location(0)
                .binding(0)
                .format(vk::Format::R32G32B32_SFLOAT)
                .offset(0),
            vk::VertexInputAttributeDescription::default()
                .location(1)
                .binding(0)
                .format(vk::Format::R32_SFLOAT)
                .offset(12),
            vk::VertexInputAttributeDescription::default()
                .location(2)
                .binding(0)
                .format(vk::Format::B8G8R8A8_UNORM)
                .offset(16),
            vk::VertexInputAttributeDescription::default()
                .location(3)
                .binding(0)
                .format(vk::Format::B8G8R8A8_UNORM)
                .offset(20),
            vk::VertexInputAttributeDescription::default()
                .location(4)
                .binding(0)
                .format(vk::Format::R32G32_SFLOAT)
                .offset(24),
        ];
        let vertex_input = vk::PipelineVertexInputStateCreateInfo::default()
            .vertex_binding_descriptions(&binding)
            .vertex_attribute_descriptions(&attributes);
        let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
            .topology(vk::PrimitiveTopology::TRIANGLE_LIST)
            .primitive_restart_enable(false);
        let viewport_state = vk::PipelineViewportStateCreateInfo::default()
            .viewport_count(1)
            .scissor_count(1);
        let multisample = vk::PipelineMultisampleStateCreateInfo::default()
            .sample_shading_enable(false)
            .rasterization_samples(vk::SampleCountFlags::TYPE_1);
        let dynamic_states = [
            vk::DynamicState::DEPTH_BIAS,
            vk::DynamicState::VIEWPORT,
            vk::DynamicState::SCISSOR,
        ];
        let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);
        let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
            .depth_test_enable(false)
            .depth_write_enable(false)
            .depth_compare_op(vk::CompareOp::ALWAYS)
            .depth_bounds_test_enable(false)
            .stencil_test_enable(false)
            .min_depth_bounds(0.0)
            .max_depth_bounds(1.0);

        let make = |key: ViewStateKey| -> Result<vk::Pipeline> {
            let raster = vk::PipelineRasterizationStateCreateInfo::default()
                .depth_clamp_enable(false)
                .rasterizer_discard_enable(false)
                .polygon_mode(vk::PolygonMode::FILL)
                .cull_mode(if key.cull != 0 {
                    vk::CullModeFlags::BACK
                } else {
                    vk::CullModeFlags::NONE
                })
                .front_face(if key.cull == 1 {
                    vk::FrontFace::CLOCKWISE
                } else {
                    vk::FrontFace::COUNTER_CLOCKWISE
                })
                .depth_bias_enable(key.depth_bias_enable)
                .line_width(1.0);
            // Retail 0x1002F820 layer pipeline table (cull 0..2 x blend 0..4):
            // 0 disabled; 1 SRC_ALPHA/ONE_MINUS_SRC_ALPHA; 2 SRC_ALPHA/ONE
            // (alpha ZERO/ONE); 3 same as 1; 4 ZERO/ONE_MINUS_SRC_ALPHA.
            let (src, dst, srca, dsta) = match key.blend {
                2 => (
                    vk::BlendFactor::SRC_ALPHA,
                    vk::BlendFactor::ONE,
                    vk::BlendFactor::ZERO,
                    vk::BlendFactor::ONE,
                ),
                3 => (
                    vk::BlendFactor::SRC_ALPHA,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                    vk::BlendFactor::ONE,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                ),
                4 => (
                    vk::BlendFactor::ZERO,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                    vk::BlendFactor::ONE,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                ),
                _ => (
                    vk::BlendFactor::SRC_ALPHA,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                    vk::BlendFactor::ONE,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                ),
            };
            let color_attachment = [vk::PipelineColorBlendAttachmentState::default()
                .color_write_mask(vk::ColorComponentFlags::RGBA)
                .blend_enable(retail_blend_enable(key.blend))
                .src_color_blend_factor(src)
                .dst_color_blend_factor(dst)
                .color_blend_op(vk::BlendOp::ADD)
                .src_alpha_blend_factor(srca)
                .dst_alpha_blend_factor(dsta)
                .alpha_blend_op(vk::BlendOp::ADD)];
            let color_blend =
                vk::PipelineColorBlendStateCreateInfo::default().attachments(&color_attachment);
            let info = vk::GraphicsPipelineCreateInfo::default()
                .stages(&stages)
                .vertex_input_state(&vertex_input)
                .input_assembly_state(&input_assembly)
                .viewport_state(&viewport_state)
                .rasterization_state(&raster)
                .multisample_state(&multisample)
                .depth_stencil_state(&depth_stencil)
                .color_blend_state(&color_blend)
                .dynamic_state(&dynamic)
                .layout(layout)
                .render_pass(render_pass)
                .subpass(0);
            let res = device.create_graphics_pipelines(pipeline_cache, &[info], None);
            res.map(|p| p[0])
                .map_err(|(_, e)| anyhow!("create overlay layer pipeline: {e}"))
        };

        let mut map = std::collections::HashMap::new();
        for cull in 0u8..=2 {
            for blend in 0u8..=4 {
                let key = ViewStateKey {
                    depth: false,
                    zwrite: false,
                    cull,
                    blend,
                    zfunc: 3,
                    depth_bias_enable: false,
                };
                map.insert(key, make(key)?);
            }
        }
        device.destroy_shader_module(vert.module, None);
        device.destroy_shader_module(frag.module, None);
        Ok(map)
    }
}

/// Create one extent-sized single-sample overlay layer image/view/framebuffer
/// (retail 0x1002D790, format 44 B8G8R8A8_UNORM / swapchain format, usage
/// COLOR_ATTACHMENT|SAMPLED, 1 mip / 1 layer).
pub(super) fn create_overlay_layer(
    instance: &ash::Instance,
    device: &ash::Device,
    physical: vk::PhysicalDevice,
    extent: vk::Extent2D,
    format: vk::Format,
    render_pass: vk::RenderPass,
) -> Result<OverlayLayer> {
    unsafe {
        let info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(format)
            .extent(vk::Extent3D {
                width: extent.width.max(1),
                height: extent.height.max(1),
                depth: 1,
            })
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::SAMPLED)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);
        let image = device.create_image(&info, None)?;
        let req = device.get_image_memory_requirements(image);
        let props = instance.get_physical_device_memory_properties(physical);
        let memory = match allocate_memory(
            instance,
            device,
            physical,
            &req,
            &props,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        ) {
            Ok(m) => m,
            Err(e) => {
                device.destroy_image(image, None);
                return Err(e);
            }
        };
        if let Err(e) = device.bind_image_memory(image, memory, 0) {
            device.destroy_image(image, None);
            device.free_memory(memory, None);
            return Err(e.into());
        }
        let view_info = vk::ImageViewCreateInfo::default()
            .image(image)
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(format)
            .subresource_range(
                vk::ImageSubresourceRange::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .base_mip_level(0)
                    .level_count(1)
                    .base_array_layer(0)
                    .layer_count(1),
            );
        let view = match device.create_image_view(&view_info, None) {
            Ok(v) => v,
            Err(e) => {
                device.destroy_image(image, None);
                device.free_memory(memory, None);
                return Err(e.into());
            }
        };
        let attachments = [view];
        let fb_info = vk::FramebufferCreateInfo::default()
            .render_pass(render_pass)
            .attachments(&attachments)
            .width(extent.width.max(1))
            .height(extent.height.max(1))
            .layers(1);
        let framebuffer = match device.create_framebuffer(&fb_info, None) {
            Ok(fb) => fb,
            Err(e) => {
                device.destroy_image_view(view, None);
                device.destroy_image(image, None);
                device.free_memory(memory, None);
                return Err(e.into());
            }
        };
        Ok(OverlayLayer {
            image,
            memory,
            view,
            framebuffer,
            descriptor: vk::DescriptorSet::null(),
        })
    }
}

pub(super) fn create_pipelines(
    device: &ash::Device,
    pipeline_cache: vk::PipelineCache,
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
    spirv: &[u32],
    samples: vk::SampleCountFlags,
) -> Result<std::collections::HashMap<crate::thrash::ViewStateKey, vk::Pipeline>> {
    use crate::thrash::ViewStateKey;
    unsafe {
        let vert = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(create_shader_module(device, spirv)?)
            .name(c"vs_main");
        let frag = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(create_shader_module(device, spirv)?)
            .name(c"fs_main");
        let stages = [vert, frag];

        let binding = [vk::VertexInputBindingDescription::default()
            .binding(0)
            .stride(size_of::<Rvx>() as u32)
            .input_rate(vk::VertexInputRate::VERTEX)];
        let attributes = [
            vk::VertexInputAttributeDescription::default()
                .location(0)
                .binding(0)
                .format(vk::Format::R32G32B32_SFLOAT)
                .offset(0),
            vk::VertexInputAttributeDescription::default()
                .location(1)
                .binding(0)
                .format(vk::Format::R32_SFLOAT)
                .offset(12),
            vk::VertexInputAttributeDescription::default()
                .location(2)
                .binding(0)
                .format(vk::Format::B8G8R8A8_UNORM)
                .offset(16),
            vk::VertexInputAttributeDescription::default()
                .location(3)
                .binding(0)
                .format(vk::Format::B8G8R8A8_UNORM)
                .offset(20),
            vk::VertexInputAttributeDescription::default()
                .location(4)
                .binding(0)
                .format(vk::Format::R32G32_SFLOAT)
                .offset(24),
        ];
        let vertex_input = vk::PipelineVertexInputStateCreateInfo::default()
            .vertex_binding_descriptions(&binding)
            .vertex_attribute_descriptions(&attributes);
        let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
            .topology(vk::PrimitiveTopology::TRIANGLE_LIST)
            .primitive_restart_enable(false);
        let viewport_state = vk::PipelineViewportStateCreateInfo::default()
            .viewport_count(1)
            .scissor_count(1);
        let multisample = vk::PipelineMultisampleStateCreateInfo::default()
            .sample_shading_enable(false)
            .rasterization_samples(samples);
        let dynamic_states = [
            vk::DynamicState::DEPTH_BIAS,
            vk::DynamicState::VIEWPORT,
            vk::DynamicState::SCISSOR,
        ];
        let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);

        let make = |key: ViewStateKey| -> Result<vk::Pipeline> {
            let raster = vk::PipelineRasterizationStateCreateInfo::default()
                .depth_clamp_enable(false)
                .rasterizer_discard_enable(false)
                .polygon_mode(vk::PolygonMode::FILL)
                .cull_mode(if key.cull != 0 {
                    vk::CullModeFlags::BACK
                } else {
                    vk::CullModeFlags::NONE
                })
                // State 2: 1 culls CCW (front faces CW), 2 culls CW.
                .front_face(if key.cull == 1 {
                    vk::FrontFace::CLOCKWISE
                } else {
                    vk::FrontFace::COUNTER_CLOCKWISE
                })
                .depth_bias_enable(key.depth_bias_enable)
                .line_width(1.0);
            // Factor sets match retail's four presets (sub_1002F820 normal
            // pipeline table, xmmword_1007D900..980):
            // 1 SRC_ALPHA/ONE_MINUS, 2 SRC_ALPHA/ONE, 3 DST_COLOR/ZERO
            // (alpha DST_ALPHA/ZERO), 4 ZERO/ONE_MINUS (alpha ZERO/ONE_MINUS).
            let (src, dst, srca, dsta) = match key.blend {
                2 => (
                    vk::BlendFactor::SRC_ALPHA,
                    vk::BlendFactor::ONE,
                    vk::BlendFactor::ONE,
                    vk::BlendFactor::ONE,
                ),
                3 => (
                    vk::BlendFactor::DST_COLOR,
                    vk::BlendFactor::ZERO,
                    vk::BlendFactor::DST_ALPHA,
                    vk::BlendFactor::ZERO,
                ),
                4 => (
                    vk::BlendFactor::ZERO,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                    vk::BlendFactor::ZERO,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                ),
                _ => (
                    vk::BlendFactor::SRC_ALPHA,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                    vk::BlendFactor::ONE,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                ),
            };
            let color_blend_attachment = [vk::PipelineColorBlendAttachmentState::default()
                .color_write_mask(vk::ColorComponentFlags::RGBA)
                .blend_enable(retail_blend_enable(key.blend))
                .src_color_blend_factor(src)
                .dst_color_blend_factor(dst)
                .color_blend_op(vk::BlendOp::ADD)
                .src_alpha_blend_factor(srca)
                .dst_alpha_blend_factor(dsta)
                .alpha_blend_op(vk::BlendOp::ADD)];
            let color_blend = vk::PipelineColorBlendStateCreateInfo::default()
                .attachments(&color_blend_attachment);
            let compare_op = if key.depth {
                match key.zfunc {
                    0 => vk::CompareOp::NEVER,
                    1 => vk::CompareOp::LESS,
                    2 => vk::CompareOp::EQUAL,
                    3 => vk::CompareOp::LESS_OR_EQUAL,
                    4 => vk::CompareOp::GREATER,
                    5 => vk::CompareOp::NOT_EQUAL,
                    6 => vk::CompareOp::GREATER_OR_EQUAL,
                    7 => vk::CompareOp::ALWAYS,
                    _ => vk::CompareOp::LESS_OR_EQUAL,
                }
            } else {
                vk::CompareOp::ALWAYS
            };
            let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
                .depth_test_enable(key.depth)
                .depth_write_enable(key.zwrite)
                .depth_compare_op(compare_op)
                .depth_bounds_test_enable(false)
                .stencil_test_enable(false)
                .min_depth_bounds(0.0)
                .max_depth_bounds(1.0);
            let info = vk::GraphicsPipelineCreateInfo::default()
                .stages(&stages)
                .vertex_input_state(&vertex_input)
                .input_assembly_state(&input_assembly)
                .viewport_state(&viewport_state)
                .rasterization_state(&raster)
                .multisample_state(&multisample)
                .depth_stencil_state(&depth_stencil)
                .color_blend_state(&color_blend)
                .dynamic_state(&dynamic)
                .layout(layout)
                .render_pass(render_pass)
                .subpass(0);
            let pipelines = device.create_graphics_pipelines(pipeline_cache, &[info], None);
            pipelines
                .map(|p| p[0])
                .map_err(|(_, e)| anyhow!("create graphics pipeline: {e}"))
        };

        let mut map = std::collections::HashMap::new();
        for depth in [true, false] {
            for zwrite in [true, false] {
                for cull in 0u8..=2 {
                    for blend in 0u8..=4 {
                        let zfuncs: &[u8] = if depth {
                            &[0, 1, 2, 3, 4, 5, 6, 7]
                        } else {
                            &[0]
                        };
                        for &zfunc in zfuncs {
                            for depth_bias_enable in [false, true] {
                                let key = ViewStateKey {
                                    depth,
                                    zwrite,
                                    cull,
                                    blend,
                                    zfunc,
                                    depth_bias_enable,
                                };
                                map.insert(key, make(key)?);
                            }
                        }
                    }
                }
            }
        }
        device.destroy_shader_module(vert.module, None);
        device.destroy_shader_module(frag.module, None);
        Ok(map)
    }
}

pub(super) unsafe fn create_shader_module(
    device: &ash::Device,
    spirv: &[u32],
) -> Result<vk::ShaderModule> {
    let info = vk::ShaderModuleCreateInfo::default().code(spirv);
    Ok(device.create_shader_module(&info, None)?)
}

pub(super) fn create_command_pool(device: &ash::Device, family: u32) -> Result<vk::CommandPool> {
    let info = vk::CommandPoolCreateInfo::default()
        .queue_family_index(family)
        .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER);
    unsafe { Ok(device.create_command_pool(&info, None)?) }
}

pub(super) unsafe fn transition_image(
    device: &ash::Device,
    cb: vk::CommandBuffer,
    image: vk::Image,
    from: vk::ImageLayout,
    to: vk::ImageLayout,
    range: vk::ImageSubresourceRange,
) {
    let barrier = vk::ImageMemoryBarrier::default()
        .old_layout(from)
        .new_layout(to)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(range)
        .src_access_mask(vk::AccessFlags::empty())
        .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE);
    device.cmd_pipeline_barrier(
        cb,
        vk::PipelineStageFlags::TOP_OF_PIPE,
        vk::PipelineStageFlags::TRANSFER,
        vk::DependencyFlags::empty(),
        &[],
        &[],
        &[barrier],
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn transition_range(
    device: &ash::Device,
    cb: vk::CommandBuffer,
    image: vk::Image,
    from: vk::ImageLayout,
    to: vk::ImageLayout,
    base_mip: u32,
    level_count: u32,
) {
    let src_access = if from == vk::ImageLayout::UNDEFINED {
        vk::AccessFlags::empty()
    } else {
        vk::AccessFlags::TRANSFER_WRITE | vk::AccessFlags::TRANSFER_READ
    };
    let barrier = vk::ImageMemoryBarrier::default()
        .old_layout(from)
        .new_layout(to)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(
            vk::ImageSubresourceRange::default()
                .aspect_mask(vk::ImageAspectFlags::COLOR)
                .base_mip_level(base_mip)
                .level_count(level_count)
                .base_array_layer(0)
                .layer_count(1),
        )
        .src_access_mask(src_access)
        .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE | vk::AccessFlags::TRANSFER_READ);
    device.cmd_pipeline_barrier(
        cb,
        vk::PipelineStageFlags::TRANSFER,
        vk::PipelineStageFlags::TRANSFER,
        vk::DependencyFlags::empty(),
        &[],
        &[],
        &[barrier],
    );
}

pub(super) fn read_spv(bytes: &[u8]) -> Result<Vec<u32>> {
    if !bytes.len().is_multiple_of(4) {
        return Err(anyhow!("SPIR-V blob is not 32-bit aligned"));
    }
    Ok(bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect())
}

/// Load the Vulkan loader. On macOS the entry point lives in the bundled
/// `libvulkan.1.dylib` (LunarG SDK / KosmicKrisp), not in the default
/// `libvulkan.dylib` name that `Entry::load` assumes.
pub(super) fn load_vulkan_entry() -> Result<ash::Entry> {
    #[cfg(target_os = "macos")]
    {
        let mut candidates: Vec<String> = Vec::new();
        if let Ok(explicit) = std::env::var("NFS4_VULKAN_LIB") {
            candidates.push(explicit);
        }
        candidates.push("@executable_path/../Frameworks/libvulkan.1.dylib".into());
        candidates.push("libvulkan.1.dylib".into());
        candidates.push("libvulkan.dylib".into());
        for candidate in &candidates {
            match unsafe { ash::Entry::load_from(candidate) } {
                Ok(entry) => {
                    log::info!("Vulkan loader: {candidate}");
                    return Ok(entry);
                }
                Err(e) => log::debug!("Vulkan loader {candidate}: {e}"),
            }
        }
    }
    unsafe { ash::Entry::load() }.context("load Vulkan loader (install the Vulkan runtime / ICD)")
}

pub(super) fn write_png(
    path: &std::path::Path,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let file = std::fs::File::create(path)?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(rgba)?;
    Ok(())
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            let _ = self.device.device_wait_idle();
            crate::pipeline_cache::save(
                &self.device,
                self.pipeline_cache,
                self.pipeline_cache_path.as_deref(),
            );
            let _ = self.take_depth_dump();
            self.destroy_overlay_resources();
            for t in &self.textures {
                if t.dead {
                    continue;
                }
                self.device.destroy_image_view(t.view, None);
                self.device.destroy_image(t.image, None);
                self.device.free_memory(t.memory, None);
            }
            for t in &self.texture_cache {
                self.device.destroy_image_view(t.view, None);
                self.device.destroy_image(t.image, None);
                self.device.free_memory(t.memory, None);
            }
            for fb in &self.framebuffers {
                self.device.destroy_framebuffer(*fb, None);
            }
            for v in &self.swapchain_views {
                self.device.destroy_image_view(*v, None);
            }
            if self.depth_view != vk::ImageView::null() {
                self.device.destroy_image_view(self.depth_view, None);
            }
            if self.depth_image != vk::Image::null() {
                self.device.destroy_image(self.depth_image, None);
            }
            if self.depth_memory != vk::DeviceMemory::null() {
                self.device.free_memory(self.depth_memory, None);
            }
            // Retail cleanup (0x1002D2F0/0x1002D620) destroys the MSAA colour
            // target image/view/memory explicitly; keep parity here.
            if self.msaa_color_view != vk::ImageView::null() {
                self.device.destroy_image_view(self.msaa_color_view, None);
            }
            if self.msaa_color_image != vk::Image::null() {
                self.device.destroy_image(self.msaa_color_image, None);
            }
            if self.msaa_color_memory != vk::DeviceMemory::null() {
                self.device.free_memory(self.msaa_color_memory, None);
            }
            if let Some(image) = self.frame_copy_image {
                self.device.destroy_image(image, None);
            }
            if let Some(memory) = self.frame_copy_memory {
                self.device.free_memory(memory, None);
            }
            if self.swapchain != vk::SwapchainKHR::null() {
                self.release_fullscreen_exclusive();
                self.swapchain_fn.destroy_swapchain(self.swapchain, None);
            }
            for p in self.pipelines.values() {
                self.device.destroy_pipeline(*p, None);
            }
            self.pipelines.clear();
            self.device
                .destroy_pipeline_layout(self.pipeline_layout, None);
            self.device.destroy_render_pass(self.render_pass, None);
            self.device
                .destroy_descriptor_pool(self.descriptor_pool, None);
            self.device
                .destroy_descriptor_set_layout(self.descriptor_layout, None);
            self.device.destroy_sampler(self.default_sampler, None);
            self.device.destroy_sampler(self.point_sampler, None);
            self.device.destroy_sampler(self.repeat_sampler, None);
            self.device.destroy_sampler(self.point_repeat_sampler, None);
            for b in &self.vertex_buffers {
                b.destroy(&self.device);
            }
            for b in &self.index_buffers {
                b.destroy(&self.device);
            }
            for b in &self.retired_vertex_buffers {
                b.destroy(&self.device);
            }
            for b in &self.retired_index_buffers {
                b.destroy(&self.device);
            }
            self.upload_buffer.destroy(&self.device);
            for slot in &self.upload_slots {
                self.device.destroy_fence(slot.fence, None);
            }
            self.uniform_buffer.destroy(&self.device);
            for s in &self.image_available {
                self.device.destroy_semaphore(*s, None);
            }
            for s in &self.render_finished {
                self.device.destroy_semaphore(*s, None);
            }
            for f in &self.in_flight {
                self.device.destroy_fence(*f, None);
            }
            self.device.destroy_command_pool(self.command_pool, None);
            crate::pipeline_cache::destroy(&self.device, self.pipeline_cache);
            self.device.destroy_device(None);
            self.surface_fn.destroy_surface(self.surface, None);
            self.instance.destroy_instance(None);
        }
    }
}

/// `VkPastPresentationTimingGOOGLE` (40 bytes) as consumed by retail
/// `0x100229E0` (`vkGetPastPresentationTimingGOOGLE`).
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) struct PastPresentationTimingGoogle {
    pub(super) present_id: u32,
    pub(super) _padding: u32,
    pub(super) desired_present_time_ns: u64,
    pub(super) actual_present_time_ns: u64,
    pub(super) earliest_present_time_ns: u64,
    pub(super) present_margin_ns: u64,
}

/// Retail `0x100229E0` / `0x10022900` present-timing window (GOOGLE display
/// timing path).  Only actual-present timestamps that strictly advance are
/// counted as intervals; every non-zero timestamp contributes a margin sample.
#[derive(Default)]
#[allow(dead_code)]
pub(super) struct PresentTimingWindow {
    pub(super) window_start_ns: u64,
    pub(super) last_actual_ns: u64,
    pub(super) interval_sum_ns: u64,
    pub(super) interval_min_ns: u64,
    pub(super) interval_max_ns: u64,
    pub(super) interval_count: u32,
    pub(super) margin_sum_ns: u64,
    pub(super) margin_count: u32,
    pub(super) actual_samples: u32,
}

#[allow(dead_code)]
impl PresentTimingWindow {
    pub(super) fn reset(&mut self, now_ns: u64) {
        *self = Self {
            window_start_ns: now_ns,
            ..Self::default()
        };
    }

    pub(super) fn record(&mut self, timing: &PastPresentationTimingGoogle) {
        if timing.actual_present_time_ns == 0 {
            return;
        }
        if self.last_actual_ns != 0 && timing.actual_present_time_ns > self.last_actual_ns {
            let delta = timing.actual_present_time_ns - self.last_actual_ns;
            self.interval_sum_ns += delta;
            if self.interval_count == 0 || delta < self.interval_min_ns {
                self.interval_min_ns = delta;
            }
            if self.interval_count == 0 || delta > self.interval_max_ns {
                self.interval_max_ns = delta;
            }
            self.interval_count += 1;
        }
        self.actual_samples += 1;
        self.margin_sum_ns += timing.present_margin_ns;
        self.margin_count += 1;
        self.last_actual_ns = timing.actual_present_time_ns;
    }

    /// Returns the retail `[PRESENT_TIMING] ...` line once the 1 s window has
    /// elapsed (0x100229E0) and resets the window (0x10022900).
    pub(super) fn maybe_log(&mut self, now_ns: u64, refresh_ns: u64) -> Option<String> {
        if self.window_start_ns == 0 {
            self.window_start_ns = now_ns;
            return None;
        }
        if now_ns.saturating_sub(self.window_start_ns) < 1_000_000_000 {
            return None;
        }
        let line = if self.interval_count != 0 && self.interval_sum_ns != 0 {
            let actual_hz =
                self.interval_count as f64 * 1_000_000_000.0 / self.interval_sum_ns as f64;
            let avg_us = (self.interval_sum_ns / self.interval_count as u64) / 1000;
            let min_us = self.interval_min_ns / 1000;
            let max_us = self.interval_max_ns / 1000;
            let margin_us = if self.margin_count != 0 {
                (self.margin_sum_ns / self.margin_count as u64) / 1000
            } else {
                0
            };
            format!(
                "[PRESENT_TIMING] actualSamples={} actualHz={:.2} interval(us avg/min/max)={}/{}/{} margin(us avg)={} refresh(us)={}",
                self.actual_samples,
                actual_hz,
                avg_us,
                min_us,
                max_us,
                margin_us,
                refresh_ns / 1000
            )
        } else {
            "[PRESENT_TIMING] no completed actual-present timestamps in this window.".to_string()
        };
        self.reset(now_ns);
        Some(line)
    }
}

/// Retail `0x10025DE0` / `0x10022840` present-wait pacing window
/// (`VK_KHR_present_wait` path; unreachable in the default final config
/// because `byte_110CF70C` is forced to 0).
#[derive(Default)]
#[allow(dead_code)]
pub(super) struct PresentPacingWindow {
    pub(super) window_start_ns: u64,
    pub(super) completed: u32,
    pub(super) timeouts: u32,
    pub(super) errors: u32,
    pub(super) wait_sum_ticks: u64,
    pub(super) wait_min_ticks: u64,
    pub(super) wait_max_ticks: u64,
}

#[allow(dead_code)]
impl PresentPacingWindow {
    pub(super) fn record(&mut self, result: i32, start_ticks: u64, end_ticks: u64) {
        match result {
            0 => {
                let delta = end_ticks.saturating_sub(start_ticks);
                self.wait_sum_ticks += delta;
                if self.completed == 0 || delta < self.wait_min_ticks {
                    self.wait_min_ticks = delta;
                }
                if self.completed == 0 || delta > self.wait_max_ticks {
                    self.wait_max_ticks = delta;
                }
                self.completed += 1;
            }
            2 => self.timeouts += 1,
            _ => self.errors += 1,
        }
    }

    /// Returns the retail `[PRESENT_PACING] ...` line once one QPC frequency
    /// (1 s) has elapsed and resets the counters (0x10022840).
    pub(super) fn maybe_log(&mut self, now_ns: u64, qpc_frequency: u64) -> Option<String> {
        if self.window_start_ns == 0 {
            self.window_start_ns = now_ns;
            return None;
        }
        if qpc_frequency == 0 || now_ns.saturating_sub(self.window_start_ns) < qpc_frequency {
            return None;
        }
        let elapsed_s = (now_ns - self.window_start_ns) as f64 / qpc_frequency as f64;
        let rate = self.completed as f64 / elapsed_s;
        let (avg_us, min_us, max_us) = if self.completed != 0 {
            (
                (self.wait_sum_ticks * 1_000_000 / qpc_frequency) / self.completed as u64,
                self.wait_min_ticks * 1_000_000 / qpc_frequency,
                self.wait_max_ticks * 1_000_000 / qpc_frequency,
            )
        } else {
            (0, 0, 0)
        };
        let line = format!(
            "[PRESENT_PACING] completed={} ({:.2}/s) timeouts={} errors={} wait(us avg/min/max)={}/{}/{}",
            self.completed, rate, self.timeouts, self.errors, avg_us, min_us, max_us
        );
        *self = Self {
            window_start_ns: now_ns,
            ..Self::default()
        };
        Some(line)
    }
}

// End of the Vulkan backend.
