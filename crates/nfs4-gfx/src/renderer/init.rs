use super::*;

impl Renderer {
    #[cfg(feature = "sdl")]
    pub fn new(window: &sdl3::video::Window, width: u32, height: u32) -> Result<Self> {
        unsafe { Self::new_inner(SurfaceSource::Sdl(window), width, height) }
    }

    #[cfg(windows)]
    pub fn new_win32(hwnd: isize, width: u32, height: u32) -> Result<Self> {
        unsafe { Self::new_inner(SurfaceSource::Win32(hwnd), width, height) }
    }

    pub(super) unsafe fn new_inner(
        source: SurfaceSource<'_>,
        width: u32,
        height: u32,
    ) -> Result<Self> {
        let entry = load_vulkan_entry()?;

        // Only the Windows and macOS FSE/portability blocks push extensions.
        #[cfg_attr(not(any(windows, target_os = "macos")), allow(unused_mut))]
        let mut extension_names: Vec<CString> = match source {
            #[cfg(feature = "sdl")]
            SurfaceSource::Sdl(window) => window
                .vulkan_instance_extensions()
                .context("SDL_Vulkan_GetInstanceExtensions")?
                .iter()
                .map(|s| CString::new(s.as_str()).unwrap())
                .collect(),
            #[cfg(windows)]
            SurfaceSource::Win32(_) => vec![
                CString::new("VK_KHR_surface").unwrap(),
                CString::new("VK_KHR_win32_surface").unwrap(),
            ],
            #[cfg(not(feature = "sdl"))]
            SurfaceSource::_Marker(_) => unreachable!(),
        };

        #[cfg(windows)]
        let win32_hwnd = match source {
            SurfaceSource::Win32(h) => h,
            #[cfg(feature = "sdl")]
            SurfaceSource::Sdl(_) => 0,
            #[cfg(not(feature = "sdl"))]
            SurfaceSource::_Marker(_) => 0,
        };
        // Mutated only by the Windows FSE block below.
        #[cfg_attr(not(windows), allow(unused_mut))]
        let mut fse_instance = false;
        #[cfg(windows)]
        if win32_hwnd != 0
            && FULLSCREEN_EXCLUSIVE_REQUESTED.load(std::sync::atomic::Ordering::Relaxed)
        {
            let available = entry
                .enumerate_instance_extension_properties(None)
                .unwrap_or_default();
            let has = |name: &str| {
                available.iter().any(|e| {
                    e.extension_name_as_c_str()
                        .map(|n| n.to_string_lossy() == name)
                        .unwrap_or(false)
                })
            };
            if has("VK_KHR_get_surface_capabilities2") && has("VK_EXT_full_screen_exclusive") {
                extension_names.push(CString::new("VK_KHR_get_surface_capabilities2").unwrap());
                extension_names.push(CString::new("VK_EXT_full_screen_exclusive").unwrap());
                fse_instance = true;
            }
        }
        #[allow(unused_mut)]
        let mut instance_flags = vk::InstanceCreateFlags::empty();
        // Portability enumeration is a MoltenVK / Intel-Mac concept. KosmicKrisp
        // is conformant and must not be forced through it, so enable it only if
        // the loader advertises it.
        #[cfg(target_os = "macos")]
        {
            let available = entry
                .enumerate_instance_extension_properties(None)
                .unwrap_or_default();
            let has_portability = available.iter().any(|e| {
                e.extension_name_as_c_str()
                    .map(|n| n.to_string_lossy() == "VK_KHR_portability_enumeration")
                    .unwrap_or(false)
            });
            if has_portability {
                extension_names.push(CString::new("VK_KHR_portability_enumeration").unwrap());
                instance_flags |= vk::InstanceCreateFlags::ENUMERATE_PORTABILITY_KHR;
            }
        }

        let app_name = CString::new("NFS4 Rust").unwrap();
        let engine_name = CString::new("nfs4-thrash").unwrap();
        let app_info = vk::ApplicationInfo::default()
            .application_name(app_name.as_c_str())
            .engine_name(engine_name.as_c_str())
            .api_version(vk::make_api_version(0, 1, 3, 0));

        let ext_ptrs: Vec<*const c_char> = extension_names.iter().map(|s| s.as_ptr()).collect();
        let instance_info = vk::InstanceCreateInfo::default()
            .application_info(&app_info)
            .enabled_extension_names(&ext_ptrs)
            .flags(instance_flags);
        let instance = entry
            .create_instance(&instance_info, None)
            .context("vkCreateInstance")?;

        let surface = match source {
            #[cfg(feature = "sdl")]
            SurfaceSource::Sdl(window) => window
                .vulkan_create_surface(instance.handle())
                .map_err(|e| anyhow!("SDL_Vulkan_CreateSurface: {e}"))?,
            #[cfg(windows)]
            SurfaceSource::Win32(hwnd) => {
                let win32_fn = ash::khr::win32_surface::Instance::new(&entry, &instance);
                let hinstance = GetModuleHandleW(std::ptr::null());
                let info = vk::Win32SurfaceCreateInfoKHR::default()
                    .hinstance(hinstance)
                    .hwnd(hwnd);
                win32_fn
                    .create_win32_surface(&info, None)
                    .context("vkCreateWin32SurfaceKHR")?
            }
            #[cfg(not(feature = "sdl"))]
            SurfaceSource::_Marker(_) => unreachable!(),
        };
        let surface_fn = ash::khr::surface::Instance::new(&entry, &instance);

        // ---------------------------------------------------- physical device
        let physicals = instance
            .enumerate_physical_devices()
            .context("enumerate physical devices")?;
        if physicals.is_empty() {
            return Err(anyhow!(
                "no Vulkan physical devices found (install a Vulkan driver; on macOS use KosmicKrisp or MoltenVK)"
            ));
        }
        let mut chosen = None;
        for pd in physicals {
            let props = instance.get_physical_device_properties(pd);
            let families = instance.get_physical_device_queue_family_properties(pd);
            for (i, fam) in families.iter().enumerate() {
                let present = surface_fn
                    .get_physical_device_surface_support(pd, i as u32, surface)
                    .unwrap_or(false);
                if fam.queue_flags.contains(vk::QueueFlags::GRAPHICS) && present {
                    log::info!(
                        "Vulkan device: {} (type {} api {})",
                        props
                            .device_name_as_c_str()
                            .unwrap_or_default()
                            .to_string_lossy(),
                        props.device_type.as_raw(),
                        props.api_version
                    );
                    chosen = Some((pd, i as u32));
                    break;
                }
            }
            if chosen.is_some() {
                break;
            }
        }
        let (physical, queue_family) =
            chosen.ok_or_else(|| anyhow!("no Vulkan device with graphics + present queue"))?;

        let priorities = [1.0f32];
        let queue_info = vk::DeviceQueueCreateInfo::default()
            .queue_family_index(queue_family)
            .queue_priorities(&priorities);

        let mut device_exts: Vec<&CStr> = vec![ash::khr::swapchain::NAME];
        // MoltenVK / KosmicKrisp expose a portability subset that must be
        // enabled when present.
        let available = instance
            .enumerate_device_extension_properties(physical)
            .unwrap_or_default();
        let has_portability = available.iter().any(|e| {
            e.extension_name_as_c_str()
                .map(|n| n == ash::khr::portability_subset::NAME)
                .unwrap_or(false)
        });
        if has_portability {
            device_exts.push(ash::khr::portability_subset::NAME);
        }
        let mut fse_supported = false;
        #[cfg(windows)]
        if fse_instance {
            let has_fse_device = available.iter().any(|e| {
                e.extension_name_as_c_str()
                    .map(|n| n == c"VK_EXT_full_screen_exclusive")
                    .unwrap_or(false)
            });
            if has_fse_device {
                device_exts.push(c"VK_EXT_full_screen_exclusive");
                fse_supported = true;
            }
        }

        // Retail 0x100238B0 probes present-id/wait and display-timing
        // capabilities and logs the result even when the final configuration
        // forces both request flags off (0x1001B4A0 lines 562-563).
        let has_ext = |name: &str| {
            available.iter().any(|e| {
                e.extension_name_as_c_str()
                    .map(|n| n.to_string_lossy() == name)
                    .unwrap_or(false)
            })
        };
        let has_google_timing = has_ext("VK_GOOGLE_display_timing");
        let has_present_id = has_ext("VK_KHR_present_id");
        let has_present_wait = has_ext("VK_KHR_present_wait");
        let mut present_id_feature = false;
        let mut present_wait_feature = false;
        if has_present_id && has_present_wait {
            let mut pid = vk::PhysicalDevicePresentIdFeaturesKHR::default();
            let mut pwait = vk::PhysicalDevicePresentWaitFeaturesKHR::default();
            let mut feat2 = vk::PhysicalDeviceFeatures2::default();
            feat2.p_next = &mut pwait as *mut _ as *mut core::ffi::c_void;
            pwait.p_next = &mut pid as *mut _ as *mut core::ffi::c_void;
            instance.get_physical_device_features2(physical, &mut feat2);
            present_id_feature = pid.present_id == vk::TRUE;
            present_wait_feature = pwait.present_wait == vk::TRUE;
        }
        log::info!(
            "[PRESENT_TIMING] requested=0 google={} presentWaitRequested=0 present_id={}/{} present_wait={}/{}",
            has_google_timing as u8,
            has_present_id as u8,
            present_id_feature as u8,
            has_present_wait as u8,
            present_wait_feature as u8
        );

        let queue_infos = [queue_info];
        let device_ext_ptrs: Vec<*const c_char> = device_exts.iter().map(|c| c.as_ptr()).collect();
        let supported = unsafe { instance.get_physical_device_features(physical) };
        let aniso = supported.sampler_anisotropy == vk::TRUE;
        let features = vk::PhysicalDeviceFeatures::default().sampler_anisotropy(aniso);
        if aniso {
            ANISOTROPY_ENABLED.store(true, std::sync::atomic::Ordering::Relaxed);
            log::info!("sampler anisotropy enabled");
        }
        let device_info = vk::DeviceCreateInfo::default()
            .queue_create_infos(&queue_infos)
            .enabled_extension_names(&device_ext_ptrs)
            .enabled_features(&features);
        let device = instance
            .create_device(physical, &device_info, None)
            .context("vkCreateDevice")?;
        let queue = device.get_device_queue(queue_family, 0);
        let pipeline_cache_path = crate::pipeline_cache::configured_path();
        let pipeline_cache =
            crate::pipeline_cache::create(&device, pipeline_cache_path.as_deref())?;
        let mut pipeline_cache_guard =
            crate::pipeline_cache::LifetimeGuard::new(&device, pipeline_cache);
        let surface_caps = surface_fn
            .get_physical_device_surface_capabilities(physical, surface)
            .context("surface capabilities")?;
        let formats = surface_fn
            .get_physical_device_surface_formats(physical, surface)
            .context("surface formats")?;
        let present_modes = surface_fn
            .get_physical_device_surface_present_modes(physical, surface)
            .context("present modes")?;

        let format = formats
            .iter()
            .find(|f| {
                f.format == vk::Format::B8G8R8A8_UNORM
                    && f.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
            })
            .or_else(|| {
                formats.iter().find(|f| {
                    f.format == vk::Format::R8G8B8A8_UNORM
                        && f.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
                })
            })
            .or_else(|| formats.first())
            .copied()
            .ok_or_else(|| anyhow!("surface exposes no formats"))?;

        // Retail 0x100249E0: FIFO by default; when the game is uncapped
        // (Performance/Misc UncappedFPS), prefer MAILBOX then IMMEDIATE then
        // FIFO.  The host sets the preference before the swapchain exists.
        let present_mode = choose_present_mode(&present_modes, present_mode_preference());
        log::info!(
            "[WINDOW] Presentation mode: {}.",
            match present_mode {
                vk::PresentModeKHR::MAILBOX => "MAILBOX",
                vk::PresentModeKHR::IMMEDIATE => "IMMEDIATE",
                _ => "FIFO",
            }
        );

        let extent = choose_extent(&surface_caps, width, height);
        let min_image_count =
            desired_swapchain_images(&surface_caps, present_mode, triple_buffer_enabled());
        log::info!(
            "TRIPLE_BUFFER enabled={} minImages={} requestedImages={} presentMode={}",
            triple_buffer_enabled() as u8,
            surface_caps.min_image_count,
            min_image_count,
            present_mode.as_raw()
        );

        let swapchain_fn = ash::khr::swapchain::Device::new(&instance, &device);
        let fse_requested_cfg =
            FULLSCREEN_EXCLUSIVE_REQUESTED.load(std::sync::atomic::Ordering::Relaxed);
        log::info!(
            "[WINDOW] exclusive requested={} instanceReady={} supported={}.",
            fse_requested_cfg as u8,
            fse_instance as u8,
            fse_supported as u8
        );
        // Mutated only by the Windows surface-capability probe below.
        #[cfg_attr(not(windows), allow(unused_mut))]
        let mut fse_requested = fse_requested_cfg && fse_supported;
        #[cfg(windows)]
        if fse_requested && win32_hwnd != 0 {
            let hmonitor = MonitorFromWindow(win32_hwnd, 2);
            if hmonitor == 0 {
                log::info!(
                    "[WINDOW] exclusive surface query unavailable; using borderless fullscreen."
                );
                fse_requested = false;
            } else {
                let caps2_fn =
                    ash::khr::get_surface_capabilities2::Instance::new(&entry, &instance);
                let win32_info =
                    vk::SurfaceFullScreenExclusiveWin32InfoEXT::default().hmonitor(hmonitor);
                let mut surface_info =
                    vk::PhysicalDeviceSurfaceInfo2KHR::default().surface(surface);
                surface_info.p_next = &win32_info as *const _ as *const std::ffi::c_void;
                let mut fse_caps = vk::SurfaceCapabilitiesFullScreenExclusiveEXT::default();
                let mut caps2 = vk::SurfaceCapabilities2KHR::default();
                caps2.p_next = &mut fse_caps as *mut _ as *mut std::ffi::c_void;
                match caps2_fn.get_physical_device_surface_capabilities2(
                    physical,
                    &surface_info,
                    &mut caps2,
                ) {
                    Ok(()) => {
                        let supported = fse_caps.full_screen_exclusive_supported == vk::TRUE;
                        log::info!(
                            "[WINDOW] exclusive surface query result=0 supported={}.",
                            supported as u8
                        );
                        if !supported {
                            fse_requested = false;
                        }
                    }
                    Err(e) => {
                        fse_requested = false;
                        log::warn!(
                            "[WINDOW] exclusive surface query result={} supported=0.",
                            e.as_raw()
                        );
                    }
                }
            }
        }
        fse_supported = fse_requested;
        #[cfg(windows)]
        let fse_hwnd = if fse_requested { win32_hwnd } else { 0 };
        #[cfg(not(windows))]
        let fse_hwnd = 0isize;
        log::info!(
            "[VULKAN] Creating swapchain: {}x{}",
            extent.width,
            extent.height
        );
        let created = create_swapchain_with_fse_retry(
            &instance,
            &device,
            &swapchain_fn,
            &surface_caps,
            surface,
            format.format,
            extent,
            &present_modes,
            present_mode,
            triple_buffer_enabled(),
            fse_requested,
            fse_hwnd,
        )?;
        let swapchain = created.swapchain;
        let swapchain_images = created.images;
        let present_mode = created.present_mode;
        let min_image_count = created.min_image_count;
        let fse_active = created.fse_active;
        let swapchain_views = create_image_views(&device, &swapchain_images, format.format)?;

        let depth_format = pick_depth_format(&instance, physical);
        // The depth attachment must use the SAME sample count as the render pass
        // and the MSAA colour target; using a fixed constant here is what made
        // 8x MSAA crash on the NVIDIA driver.
        let sample_count = pick_sample_count(&instance, physical);
        let msaa_props = instance.get_physical_device_properties(physical);
        let msaa_supported = msaa_props.limits.framebuffer_color_sample_counts
            & msaa_props.limits.framebuffer_depth_sample_counts;
        log::info!(
            "[QUALITY] MSAA={}x level={} requested={}x supported=0x{:X}.",
            sample_count.as_raw(),
            MSAA_LEVEL.load(std::sync::atomic::Ordering::Relaxed),
            MSAA_REQUEST.load(std::sync::atomic::Ordering::Relaxed),
            msaa_supported.as_raw()
        );
        let (depth_image, depth_memory, depth_view) = create_depth(
            &instance,
            &device,
            physical,
            extent,
            depth_format,
            sample_count,
        )?;

        let (msaa_image, msaa_memory, msaa_view) = create_color_target(
            &instance,
            &device,
            physical,
            extent,
            format.format,
            sample_count,
        )?;
        let render_pass = create_render_pass(&device, format.format, depth_format, sample_count)?;
        let framebuffers = create_framebuffers(
            &device,
            &render_pass,
            &swapchain_views,
            msaa_view,
            depth_view,
            extent,
        )?;

        // -------------------------------------------------------- descriptors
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
            vk::DescriptorSetLayoutBinding::default()
                .binding(2)
                .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT),
        ];
        let dsl_info = vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings);
        let descriptor_layout = device.create_descriptor_set_layout(&dsl_info, None)?;

        let pool_sizes = [
            vk::DescriptorPoolSize::default()
                .ty(vk::DescriptorType::SAMPLED_IMAGE)
                .descriptor_count(MAX_DRAWS_PER_FRAME),
            vk::DescriptorPoolSize::default()
                .ty(vk::DescriptorType::SAMPLER)
                .descriptor_count(MAX_DRAWS_PER_FRAME),
            vk::DescriptorPoolSize::default()
                .ty(vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC)
                .descriptor_count(MAX_DRAWS_PER_FRAME),
        ];
        let pool_info = vk::DescriptorPoolCreateInfo::default()
            .pool_sizes(&pool_sizes)
            .max_sets(MAX_DRAWS_PER_FRAME)
            .flags(vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET);
        let descriptor_pool = device.create_descriptor_pool(&pool_info, None)?;

        let set_layouts = [descriptor_layout];
        let layout_info = vk::PipelineLayoutCreateInfo::default().set_layouts(&set_layouts);
        let pipeline_layout = device.create_pipeline_layout(&layout_info, None)?;

        let vert_spv = read_spv(include_bytes!(concat!(env!("OUT_DIR"), "/thrash.spv")))?;
        let pipelines = create_pipelines(
            &device,
            pipeline_cache,
            render_pass,
            pipeline_layout,
            &vert_spv,
            sample_count,
        )?;

        // ------------------------------------------------------------- buffers
        let mem_props = instance.get_physical_device_memory_properties(physical);
        let mut vertex_buffers = Vec::with_capacity(MAX_FRAMES_IN_FLIGHT);
        let mut index_buffers = Vec::with_capacity(MAX_FRAMES_IN_FLIGHT);
        for _ in 0..MAX_FRAMES_IN_FLIGHT {
            vertex_buffers.push(Buffer::new(
                &instance,
                &device,
                physical,
                VERTEX_BUFFER_SIZE,
                vk::BufferUsageFlags::VERTEX_BUFFER,
                &mem_props,
            )?);
            index_buffers.push(Buffer::new(
                &instance,
                &device,
                physical,
                INDEX_BUFFER_SIZE,
                vk::BufferUsageFlags::INDEX_BUFFER,
                &mem_props,
            )?);
        }
        let upload_buffer = Buffer::new(
            &instance,
            &device,
            physical,
            // Retail: "Texture upload ring ready (8 slots x 2048 KiB)".
            8 * 2048 * 1024,
            vk::BufferUsageFlags::TRANSFER_SRC,
            &mem_props,
        )?;
        let limits = instance.get_physical_device_properties(physical).limits;
        let uniform_stride = (limits.min_uniform_buffer_offset_alignment as u64).max(256);
        let uniform_buffer = Buffer::new(
            &instance,
            &device,
            physical,
            uniform_stride * MAX_DRAWS_PER_FRAME as u64,
            vk::BufferUsageFlags::UNIFORM_BUFFER,
            &mem_props,
        )?;

        let command_pool = create_command_pool(&device, queue_family)?;
        let command_buffers = device.allocate_command_buffers(
            &vk::CommandBufferAllocateInfo::default()
                .command_pool(command_pool)
                .level(vk::CommandBufferLevel::PRIMARY)
                .command_buffer_count(MAX_FRAMES_IN_FLIGHT as u32),
        )?;
        let upload_slot_cbs = device.allocate_command_buffers(
            &vk::CommandBufferAllocateInfo::default()
                .command_pool(command_pool)
                .level(vk::CommandBufferLevel::PRIMARY)
                .command_buffer_count(UPLOAD_SLOT_COUNT as u32),
        )?;
        let slot_fence_info = vk::FenceCreateInfo::default();
        let mut upload_slots = Vec::with_capacity(UPLOAD_SLOT_COUNT);
        for cb in upload_slot_cbs {
            let fence = device.create_fence(&slot_fence_info, None)?;
            upload_slots.push(UploadSlot {
                cb,
                fence,
                in_flight: false,
            });
        }

        let semaphore_info = vk::SemaphoreCreateInfo::default();
        let fence_info = vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED);
        let mut image_available = Vec::new();
        let mut in_flight = Vec::new();
        for _ in 0..MAX_FRAMES_IN_FLIGHT {
            image_available.push(
                device
                    .create_semaphore(&semaphore_info, None)
                    .map_err(|e| {
                        log::error!("[VULKAN] failed to create acquire semaphore.");
                        e
                    })?,
            );
            in_flight.push(device.create_fence(&fence_info, None)?);
        }
        // Retail 0x1002E470 allocates one present semaphore per swapchain
        // image (present=3 for a 3-image chain); index render_finished by the
        // acquired image instead of the frame-in-flight slot.
        let mut render_finished = Vec::new();
        let present_semaphores = swapchain_images.len().max(1);
        for i in 0..present_semaphores {
            render_finished.push(
                device
                    .create_semaphore(&semaphore_info, None)
                    .map_err(|e| {
                        log::error!(
                            "[VULKAN] failed to create present semaphore {}/{}.",
                            i + 1,
                            present_semaphores
                        );
                        e
                    })?,
            );
        }
        log::info!(
            "[VULKAN] presentation semaphores: acquire=1 present={}.",
            render_finished.len()
        );

        let anisotropy_level = ANISOTROPY_LEVEL.load(std::sync::atomic::Ordering::Relaxed);
        let requested_anisotropy: f32 = match anisotropy_level {
            0 => 1.0,
            1 => 2.0,
            2 => 4.0,
            3 => 8.0,
            _ => 16.0,
        };
        let max_anisotropy = if ANISOTROPY_ENABLED.load(std::sync::atomic::Ordering::Relaxed) {
            requested_anisotropy
                .min(limits.max_sampler_anisotropy)
                .max(1.0)
        } else {
            1.0
        };
        let anisotropy = max_anisotropy > 1.0;
        log::info!(
            "[QUALITY] anisotropic filtering={} level={} requested={:.1}x max={:.1}x (device limit {:.1}x).",
            anisotropy as u8,
            ANISOTROPY_RAW_LEVEL.load(std::sync::atomic::Ordering::Relaxed),
            requested_anisotropy,
            max_anisotropy,
            limits.max_sampler_anisotropy
        );
        let sampler_info = vk::SamplerCreateInfo::default()
            .mag_filter(vk::Filter::LINEAR)
            .min_filter(vk::Filter::LINEAR)
            .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
            // D3D state 13 is almost always CLAMP in NFS4 (the game sends 0
            // for menus/HUD); wrapping here makes atlas/cursor quads tile.
            .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
            .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
            .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE)
            .anisotropy_enable(anisotropy)
            .max_anisotropy(max_anisotropy)
            .mip_lod_bias(
                std::env::var("NFS4_MIP_BIAS")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(0.0),
            )
            .min_lod(0.0)
            .max_lod(16.0);
        let default_sampler = device.create_sampler(&sampler_info, None)?;
        // Nearest-neighbour sampler for HUD art: the retail HUD sprites are tiny
        // (e.g. 61x38) and are upscaled with point sampling, giving the blocky
        // look the reference screenshots show.
        let point_sampler = device.create_sampler(
            &vk::SamplerCreateInfo::default()
                .mag_filter(vk::Filter::NEAREST)
                .min_filter(vk::Filter::NEAREST)
                .mipmap_mode(vk::SamplerMipmapMode::NEAREST)
                .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                .max_lod(0.0),
            None,
        )?;
        let repeat_sampler = device.create_sampler(
            &vk::SamplerCreateInfo::default()
                .mag_filter(vk::Filter::LINEAR)
                .min_filter(vk::Filter::LINEAR)
                .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
                .address_mode_u(vk::SamplerAddressMode::REPEAT)
                .address_mode_v(vk::SamplerAddressMode::REPEAT)
                .address_mode_w(vk::SamplerAddressMode::REPEAT)
                .anisotropy_enable(anisotropy)
                .max_anisotropy(max_anisotropy)
                .mip_lod_bias(
                    std::env::var("NFS4_MIP_BIAS")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(0.0),
                )
                .min_lod(0.0)
                .max_lod(16.0),
            None,
        )?;
        let point_repeat_sampler = device.create_sampler(
            &vk::SamplerCreateInfo::default()
                .mag_filter(vk::Filter::NEAREST)
                .min_filter(vk::Filter::NEAREST)
                .mipmap_mode(vk::SamplerMipmapMode::NEAREST)
                .address_mode_u(vk::SamplerAddressMode::REPEAT)
                .address_mode_v(vk::SamplerAddressMode::REPEAT)
                .address_mode_w(vk::SamplerAddressMode::REPEAT)
                .max_lod(0.0),
            None,
        )?;

        let swapchain_transfer_src = surface_caps
            .supported_usage_flags
            .contains(vk::ImageUsageFlags::TRANSFER_SRC);
        let (frame_copy_image, frame_copy_memory) = if swapchain_transfer_src {
            match create_frame_copy(&instance, &device, physical, extent, format.format) {
                Ok((image, memory)) => (Some(image), Some(memory)),
                Err(e) => {
                    log::warn!("persistent frame copy image unavailable: {e:#}");
                    (None, None)
                }
            }
        } else {
            (None, None)
        };

        // Round 736: optional per-sample depth probe.  Created lazily only when
        // NFS4_MSAA_DEPTH_DUMP is set; it never touches the normal frame path.
        let depth_dump = match std::env::var_os("NFS4_MSAA_DEPTH_DUMP") {
            Some(_) if !depth_dump_enabled_for(sample_count) => {
                log::warn!(
                    "[DEBUG] MSAA depth probe requires 8x samples (active {}x); disabled",
                    sample_count.as_raw()
                );
                None
            }
            Some(path) => match create_depth_dump(
                &instance,
                &device,
                physical,
                pipeline_cache,
                depth_view,
                msaa_view,
                std::path::PathBuf::from(path),
            ) {
                Ok(d) => {
                    log::info!("[DEBUG] MSAA depth probe armed");
                    Some(d)
                }
                Err(e) => {
                    log::error!("[DEBUG] MSAA depth probe unavailable: {e:#}");
                    None
                }
            },
            None => None,
        };

        let pipeline_cache = pipeline_cache_guard.disarm();
        drop(pipeline_cache_guard);
        let mut renderer = Self {
            depth_bias: 0.0,
            // Round382: retail frame1455/1493 pipeline448 dynamic values are
            // vkCmdSetDepthBias(constant=-1, slope=0, clamp=0) (XML chunks
            // 1685/1833; reset 0 at1709/1845).  Only pipelines with
            // depthBiasEnable=true (ThrashDriver::view_state_key auto rule)
            // consume these; all other pipelines ignore them.
            depth_bias_constant: -1.0,
            depth_bias_slope: 0.0,
            depth_bias_clamp: 0.0,
            gamma: 1.0,
            alpha_func: 0,
            alpha_reference: 0.0,
            fog_mode: 0,
            fog_density: 0.0,
            fog_near: 0.0,
            fog_far: 1.0,
            fog_depth_near: 0.0,
            fog_depth_far: 1.0,
            fog_color: [0.0; 3],
            // bit1 alpha test (existing behaviour) + bit2 perspective UV
            // (retail default=on; game global 0x7C3D58 polls to clear it).
            flags: 6,
            overlay_layer_clear_pass: vk::RenderPass::null(),
            overlay_layer_load_pass: vk::RenderPass::null(),
            overlay_composite_pass: vk::RenderPass::null(),
            overlay_descriptor_layout: vk::DescriptorSetLayout::null(),
            overlay_descriptor_pool: vk::DescriptorPool::null(),
            overlay_sampler: vk::Sampler::null(),
            overlay_composite_layout: vk::PipelineLayout::null(),
            overlay_composite_pipeline: vk::Pipeline::null(),
            overlay_pipelines: std::collections::HashMap::new(),
            overlay_layers: Vec::new(),
            overlay_composite_framebuffers: Vec::new(),
            overlay_state: OverlayFrameState::default(),
            render_pass_phase: RenderPassPhase::Closed,
            depth_dump,
            depth_dump_recorded: false,
            depth_dump_written: false,
            _entry: entry,
            instance,
            surface,
            surface_fn,
            physical,
            device,
            queue,
            queue_family,
            pipeline_cache,
            pipeline_cache_path,
            swapchain_fn,
            swapchain,
            swapchain_images,
            #[cfg(windows)]
            hwnd: win32_hwnd,
            fse_supported,
            fse_active,
            swapchain_views,
            format: format.format,
            present_mode,
            extent,
            render_pass,
            pipeline_layout,
            pipelines,
            view_key: crate::thrash::ViewStateKey {
                depth: true,
                zwrite: true,
                cull: 0,
                blend: 1,
                zfunc: 3,
                depth_bias_enable: false,
            },
            depth_image,
            depth_memory,
            depth_view,
            sample_count,
            msaa_color_image: msaa_image,
            msaa_color_memory: msaa_memory,
            msaa_color_view: msaa_view,
            framebuffers,
            command_pool,
            command_buffers,
            image_available,
            render_finished,
            in_flight,
            frame: 0,
            frame_index: 0,
            vertex_buffers,
            index_buffers,
            vertex_cursor: 0,
            index_cursor: 0,
            retired_vertex_buffers: Vec::new(),
            retired_index_buffers: Vec::new(),
            vertex_bind_dirty: false,
            index_bind_dirty: false,
            uploaded_images: std::collections::HashSet::new(),
            ready_images: std::collections::HashSet::new(),
            upload_buffer,
            upload_slots,
            next_upload_slot: 0,
            descriptor_pool,
            descriptor_layout,
            uniform_buffer,
            uniform_cursor: 0,
            uniform_stride,
            default_sampler,
            point_sampler,
            repeat_sampler,
            point_repeat_sampler,
            point_descriptors: std::collections::HashMap::new(),
            repeat_descriptors: std::collections::HashMap::new(),
            use_point: false,
            use_repeat: false,
            textures: Vec::new(),
            texture_cache: Vec::new(),
            white_texture: TextureId(u32::MAX),
            clear_color: [0.0, 0.0, 0.0, 1.0],
            draw_calls: 0,
            triangles: 0,
            recreate: false,
            acquire_suboptimal: false,
            device_lost: false,
            current_pipeline: None,
            min_image_count,
            current_image: 0,
            capture_path: None,
            readback: false,
            last_frame: Vec::new(),
            last_frame_size: (0, 0),
            scissor: None,
            hud_fit_rect: None,
            overlay_draw_counts: [0; 2],
            hud_fit_draws: 0,
            viewport_dirty: true,
            clear_enabled: true,
            freeze_tex: None,
            freeze_request: false,
            freeze_auto: false,
            freeze_best: 0,
            freeze_attempts: 0,
            freeze_ready: false,
            frame_copy_image,
            frame_copy_memory,
            frame_copy_extent: extent,
            frame_copy_layout: vk::ImageLayout::UNDEFINED,
            frame_copy_format: format.format,
            swapchain_transfer_src,
            pace_base: None,
            logical: vk::Rect2D {
                offset: vk::Offset2D { x: 0, y: 0 },
                extent,
            },
            window_size: (width, height),
            _extensions: extension_names,
        };

        let white = [255u8, 255, 255, 255];
        renderer.white_texture = renderer.create_texture(1, 1, &white)?;
        if let Err(e) = renderer.init_overlay_resources() {
            renderer.destroy_overlay_resources();
            return Err(e);
        }
        Ok(renderer)
    }
}
