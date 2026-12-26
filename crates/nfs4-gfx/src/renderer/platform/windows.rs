//! Windows window-system integration for the renderer: Win32 surfaces,
//! `VK_EXT_full_screen_exclusive`, and the high-resolution waitable timer
//! used for retail THRASH pacing.

use std::ffi::{CStr, CString};
use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use ash::vk;

use super::super::helpers;
use super::super::helpers::*;
use super::super::{
    alternate_present_mode, choose_present_mode, desired_swapchain_images,
    fullscreen_exclusive_requested, present_mode_preference, triple_buffer_enabled, Renderer,
};
use super::{CreatedSwapchain, SurfaceSource};

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> isize;
    fn CreateWaitableTimerExW(
        attrs: *const std::ffi::c_void,
        name: *const u16,
        flags: u32,
        access: u32,
    ) -> isize;
    fn CreateWaitableTimerW(attrs: *const std::ffi::c_void, manual: i32, name: *const u16)
        -> isize;
    fn SetWaitableTimer(
        timer: isize,
        due: *const i64,
        period: i32,
        completion: *const std::ffi::c_void,
        arg: *const std::ffi::c_void,
        resume: i32,
    ) -> i32;
    fn WaitForSingleObject(handle: isize, ms: u32) -> u32;
    fn Sleep(ms: u32);
}
#[link(name = "user32")]
extern "system" {
    fn MonitorFromWindow(hwnd: isize, flags: u32) -> isize;
    fn GetForegroundWindow() -> isize;
    fn IsWindowVisible(hwnd: isize) -> i32;
    fn IsIconic(hwnd: isize) -> i32;
}

/// Retail 0x10007A70 uses a high-resolution waitable timer for mode/FPS
/// pacing; `std::thread::sleep` on Windows has ~15.6ms granularity.
pub(in crate::renderer) fn sleep_precise(d: Duration) {
    unsafe {
        use std::sync::OnceLock;
        static TIMER: OnceLock<isize> = OnceLock::new();
        let timer = *TIMER.get_or_init(|| {
            // CREATE_WAITABLE_TIMER_HIGH_RESOLUTION = 2; TIMER_ALL_ACCESS.
            let h = CreateWaitableTimerExW(std::ptr::null(), std::ptr::null(), 2, 0x1F_0003);
            if h != 0 {
                h
            } else {
                CreateWaitableTimerW(std::ptr::null(), 0, std::ptr::null())
            }
        });
        if timer != 0 {
            let nanos = d.as_nanos().max(100);
            let due = -((nanos / 100) as i64);
            if SetWaitableTimer(timer, &due, 0, std::ptr::null(), std::ptr::null(), 0) != 0 {
                let _ = WaitForSingleObject(timer, u32::MAX);
                return;
            }
        }
    }
    std::thread::sleep(d);
}

/// Retail 0x100249E0: acquire FSE; if it returns INITIALIZATION_FAILED while
/// the window is visible but not foreground, wait up to 250 ms for the window
/// to become foreground and retry once.
unsafe fn acquire_fse_with_retry(
    instance: &ash::Instance,
    device: &ash::Device,
    swapchain: vk::SwapchainKHR,
    hwnd: isize,
) -> bool {
    let fse = ash::ext::full_screen_exclusive::Device::new(instance, device);
    let mut res = fse.acquire_full_screen_exclusive_mode(swapchain);
    if let Err(e) = res {
        if e == vk::Result::ERROR_INITIALIZATION_FAILED
            && GetForegroundWindow() != hwnd
            && IsWindowVisible(hwnd) != 0
            && IsIconic(hwnd) == 0
        {
            let mut waited_ms = 0u32;
            for _ in 0..40 {
                Sleep(10);
                waited_ms += 10;
                if GetForegroundWindow() == hwnd {
                    res = fse.acquire_full_screen_exclusive_mode(swapchain);
                    break;
                }
            }
            log::info!(
                "[WINDOW] exclusive foreground retry result={} waitedMs={}.",
                match res {
                    Ok(()) => 0,
                    Err(e) => e.as_raw(),
                },
                waited_ms
            );
        }
    }
    match res {
        Ok(()) => {
            log::info!("[WINDOW] Exclusive fullscreen: active.");
            true
        }
        Err(e) => {
            log::warn!(
                "[WINDOW] Exclusive fullscreen unavailable (Vulkan result {}); trying another presentation mode.",
                e.as_raw()
            );
            false
        }
    }
}

/// Create a Win32 Vulkan surface for the HWND handed to the retail driver.
pub(in crate::renderer) unsafe fn create_win32_surface(
    entry: &ash::Entry,
    instance: &ash::Instance,
    hwnd: isize,
) -> Result<vk::SurfaceKHR> {
    let win32_fn = ash::khr::win32_surface::Instance::new(entry, instance);
    let info = vk::Win32SurfaceCreateInfoKHR::default()
        .hinstance(GetModuleHandleW(std::ptr::null()))
        .hwnd(hwnd);
    win32_fn
        .create_win32_surface(&info, None)
        .context("vkCreateWin32SurfaceKHR")
}

/// Create a swapchain, attaching the Win32 full-screen-exclusive `pNext`
/// chain when an HWND is given.
unsafe fn create_win32_swapchain(
    swapchain_fn: &ash::khr::swapchain::Device,
    caps: &vk::SurfaceCapabilitiesKHR,
    surface: vk::SurfaceKHR,
    min_image_count: u32,
    format: vk::Format,
    present_mode: vk::PresentModeKHR,
    extent: vk::Extent2D,
    fse_hwnd: isize,
) -> Result<(vk::SwapchainKHR, Vec<vk::Image>)> {
    let mut info = helpers::swapchain_create_info(
        caps,
        surface,
        min_image_count,
        format,
        present_mode,
        extent,
    );
    if fse_hwnd != 0 {
        let hmonitor = MonitorFromWindow(fse_hwnd, 2);
        if hmonitor != 0 {
            let win32_info =
                vk::SurfaceFullScreenExclusiveWin32InfoEXT::default().hmonitor(hmonitor);
            let mut fse_info = vk::SurfaceFullScreenExclusiveInfoEXT::default()
                .full_screen_exclusive(vk::FullScreenExclusiveEXT::ALLOWED);
            fse_info.p_next = &win32_info as *const _ as *mut std::ffi::c_void;
            info.p_next = &fse_info as *const _ as *const std::ffi::c_void;
            return helpers::create_swapchain_with_info(swapchain_fn, &info);
        }
    }
    helpers::create_swapchain_with_info(swapchain_fn, &info)
}

/// Windows-specific renderer state (HWND and exclusive-fullscreen status).
pub(in crate::renderer) struct Platform {
    hwnd: isize,
    fse_instance: bool,
    fse_supported: bool,
    fse_active: bool,
}

impl Platform {
    pub(in crate::renderer) fn new(source: &SurfaceSource<'_>) -> Self {
        Self {
            hwnd: source.win32_hwnd(),
            fse_instance: false,
            fse_supported: false,
            fse_active: false,
        }
    }

    /// Probe and add the Windows-only instance extensions; returns the
    /// instance flags to use (always empty on Windows).
    pub(in crate::renderer) unsafe fn prepare_instance(
        &mut self,
        entry: &ash::Entry,
        extension_names: &mut Vec<CString>,
    ) -> vk::InstanceCreateFlags {
        if self.hwnd != 0 && fullscreen_exclusive_requested() {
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
                self.fse_instance = true;
            }
        }
        vk::InstanceCreateFlags::empty()
    }

    pub(in crate::renderer) fn fse_instance(&self) -> bool {
        self.fse_instance
    }

    pub(in crate::renderer) fn fse_supported(&self) -> bool {
        self.fse_supported
    }

    /// Add the Windows-only device extension and report whether it is
    /// available.
    pub(in crate::renderer) fn add_device_extensions(
        &mut self,
        available: &[vk::ExtensionProperties],
        device_exts: &mut Vec<&'static CStr>,
    ) -> bool {
        if self.fse_instance
            && available.iter().any(|e| {
                e.extension_name_as_c_str()
                    .map(|n| n == c"VK_EXT_full_screen_exclusive")
                    .unwrap_or(false)
            })
        {
            device_exts.push(c"VK_EXT_full_screen_exclusive");
            self.fse_supported = true;
        }
        self.fse_supported
    }

    /// Query whether the surface actually supports exclusive fullscreen and
    /// remember the final request state.
    pub(in crate::renderer) unsafe fn probe_fse_request(
        &mut self,
        entry: &ash::Entry,
        instance: &ash::Instance,
        physical: vk::PhysicalDevice,
        surface: vk::SurfaceKHR,
        requested_cfg: bool,
    ) {
        let mut fse_requested = requested_cfg && self.fse_supported;
        if fse_requested && self.hwnd != 0 {
            let hmonitor = MonitorFromWindow(self.hwnd, 2);
            if hmonitor == 0 {
                log::info!(
                    "[WINDOW] exclusive surface query unavailable; using borderless fullscreen."
                );
                fse_requested = false;
            } else {
                let caps2_fn = ash::khr::get_surface_capabilities2::Instance::new(entry, instance);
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
        self.fse_supported = fse_requested;
    }

    /// Create a swapchain with the selected present mode; when exclusive
    /// fullscreen was requested, try retail 0x100249E0's alternate MAILBOX <->
    /// IMMEDIATE retry, then fall back to a borderless swapchain without the
    /// FSE pNext chain.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::renderer) unsafe fn create_swapchain(
        &mut self,
        instance: &ash::Instance,
        device: &ash::Device,
        swapchain_fn: &ash::khr::swapchain::Device,
        caps: &vk::SurfaceCapabilitiesKHR,
        surface: vk::SurfaceKHR,
        format: vk::Format,
        extent: vk::Extent2D,
        present_modes: &[vk::PresentModeKHR],
        preferred_present_mode: vk::PresentModeKHR,
        triple: bool,
    ) -> Result<CreatedSwapchain> {
        let mut present_mode = preferred_present_mode;
        let mut min_image_count = desired_swapchain_images(caps, present_mode, triple);
        // `probe_fse_request` already folded the request flag into
        // `fse_supported`; reuse that snapshot so a flag change after the
        // probe cannot change the swapchain that was just probed for.
        let fse_hwnd = if self.fse_supported && self.hwnd != 0 {
            self.hwnd
        } else {
            0
        };
        if fse_hwnd == 0 {
            return super::create_basic_swapchain(
                swapchain_fn,
                caps,
                surface,
                min_image_count,
                format,
                preferred_present_mode,
                extent,
            );
        }
        let (mut swapchain, mut images) = create_win32_swapchain(
            swapchain_fn,
            caps,
            surface,
            min_image_count,
            format,
            present_mode,
            extent,
            fse_hwnd,
        )?;
        let mut fse_active = false;
        if fse_hwnd != 0 {
            fse_active = acquire_fse_with_retry(instance, device, swapchain, fse_hwnd);
            if !fse_active {
                let recreate_borderless =
                    |present_mode: vk::PresentModeKHR,
                     swapchain: vk::SwapchainKHR|
                     -> Result<(vk::SwapchainKHR, Vec<vk::Image>, u32)> {
                        let fallback_count = desired_swapchain_images(caps, present_mode, triple);
                        swapchain_fn.destroy_swapchain(swapchain, None);
                        let (s3, i3) = create_win32_swapchain(
                            swapchain_fn,
                            caps,
                            surface,
                            fallback_count,
                            format,
                            present_mode,
                            extent,
                            0,
                        )?;
                        log::info!(
                            "full-screen exclusive fallback present={} borderless",
                            present_mode.as_raw()
                        );
                        Ok((s3, i3, fallback_count))
                    };
                if let Some(alt) = alternate_present_mode(present_mode, present_modes) {
                    swapchain_fn.destroy_swapchain(swapchain, None);
                    let alt_count = desired_swapchain_images(caps, alt, triple);
                    let (s2, i2) = create_win32_swapchain(
                        swapchain_fn,
                        caps,
                        surface,
                        alt_count,
                        format,
                        alt,
                        extent,
                        fse_hwnd,
                    )?;
                    if acquire_fse_with_retry(instance, device, s2, fse_hwnd) {
                        swapchain = s2;
                        images = i2;
                        present_mode = alt;
                        min_image_count = alt_count;
                        fse_active = true;
                        log::info!(
                            "full-screen exclusive alternate retry present={} active",
                            alt.as_raw()
                        );
                    } else {
                        let fallback_present = preferred_present_mode;
                        let (s3, i3, n3) = recreate_borderless(fallback_present, s2)?;
                        swapchain = s3;
                        images = i3;
                        present_mode = fallback_present;
                        min_image_count = n3;
                    }
                } else {
                    let fallback_present = preferred_present_mode;
                    let (s3, i3, n3) = recreate_borderless(fallback_present, swapchain)?;
                    swapchain = s3;
                    images = i3;
                    present_mode = fallback_present;
                    min_image_count = n3;
                }
            }
        }
        self.fse_active = fse_active;
        Ok(CreatedSwapchain {
            swapchain,
            images,
            present_mode,
            min_image_count,
            fse_active,
        })
    }

    pub(in crate::renderer) fn set_fse_active(&mut self, active: bool) {
        self.fse_active = active;
    }

    pub(in crate::renderer) fn hwnd(&self) -> isize {
        self.hwnd
    }

    pub(in crate::renderer) fn set_hwnd(&mut self, hwnd: isize) {
        self.hwnd = hwnd;
    }

    pub(in crate::renderer) unsafe fn release_fullscreen_exclusive(
        &mut self,
        instance: &ash::Instance,
        device: &ash::Device,
        swapchain: vk::SwapchainKHR,
    ) {
        if self.fse_supported && self.fse_active {
            let fse = ash::ext::full_screen_exclusive::Device::new(instance, device);
            match fse.release_full_screen_exclusive_mode(swapchain) {
                Ok(()) => log::info!("[WINDOW] exclusive release result=0."),
                Err(e) => log::warn!("[WINDOW] exclusive release result={}.", e.as_raw()),
            }
            self.fse_active = false;
        }
    }

    pub(in crate::renderer) unsafe fn reacquire_fse_on_lost(
        &mut self,
        instance: &ash::Instance,
        device: &ash::Device,
        swapchain: vk::SwapchainKHR,
    ) {
        if self.fse_supported && self.hwnd != 0 {
            let ok = acquire_fse_with_retry(instance, device, swapchain, self.hwnd);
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
}

pub(in crate::renderer) fn load_vulkan_entry() -> Result<ash::Entry> {
    unsafe { ash::Entry::load() }.context("load Vulkan loader (install the Vulkan runtime / ICD)")
}

/// Recover from `VK_ERROR_SURFACE_LOST_KHR`: recreate the Win32 surface from
/// the remembered HWND when possible.
pub(in crate::renderer) unsafe fn recover_native_surface(
    renderer: &mut super::super::Renderer,
) -> Result<bool> {
    let hwnd = renderer.platform.hwnd();
    let (w, h) = renderer.window_size;
    if hwnd != 0 && w != 0 && h != 0 {
        renderer.replace_win32_window(hwnd, w, h)?;
        return Ok(true);
    }
    Ok(false)
}

impl Renderer {
    /// Retail 0x10024890: the game can report a new HWND at runtime.  Keep
    /// the device, render pass, pipelines and all textures alive; replace the
    /// surface and rebuild only the swapchain-dependent resources.
    pub unsafe fn replace_win32_window(
        &mut self,
        hwnd: isize,
        width: u32,
        height: u32,
    ) -> Result<()> {
        if width == 0 || height == 0 {
            return Ok(());
        }
        self.device.device_wait_idle()?;
        let new_surface = create_win32_surface(&self._entry, &self.instance, hwnd)?;
        let queries: Result<(
            Vec<vk::SurfaceFormatKHR>,
            vk::SurfaceCapabilitiesKHR,
            Vec<vk::PresentModeKHR>,
        )> = (|| {
            let formats = self
                .surface_fn
                .get_physical_device_surface_formats(self.physical, new_surface)?;
            let caps = self
                .surface_fn
                .get_physical_device_surface_capabilities(self.physical, new_surface)?;
            let present_modes = self
                .surface_fn
                .get_physical_device_surface_present_modes(self.physical, new_surface)?;
            Ok((formats, caps, present_modes))
        })();
        let (formats, caps, present_modes) = match queries {
            Ok(v) => v,
            Err(e) => {
                self.surface_fn.destroy_surface(new_surface, None);
                return Err(e);
            }
        };
        if !formats
            .iter()
            .any(|f| f.format == self.format && f.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR)
        {
            self.surface_fn.destroy_surface(new_surface, None);
            return Err(anyhow!(
                "new HWND surface does not support the active format"
            ));
        }
        let present_mode = if present_modes.contains(&self.present_mode) {
            self.present_mode
        } else {
            choose_present_mode(&present_modes, present_mode_preference())
        };
        let extent = choose_extent(&caps, width, height);
        // Validate the replacement surface before dropping the old probe; the
        // format-mismatch early return above leaves the old swapchain/probe intact.
        let depth_dump_path = self.take_depth_dump();

        self.destroy_overlay_resources();
        for fb in self.framebuffers.drain(..) {
            self.device.destroy_framebuffer(fb, None);
        }
        for view in self.swapchain_views.drain(..) {
            self.device.destroy_image_view(view, None);
        }
        self.release_fullscreen_exclusive();
        self.swapchain_fn.destroy_swapchain(self.swapchain, None);
        self.swapchain = vk::SwapchainKHR::null();
        self.surface_fn.destroy_surface(self.surface, None);
        self.surface = new_surface;
        self.device.destroy_image_view(self.depth_view, None);
        self.device.destroy_image(self.depth_image, None);
        self.device.free_memory(self.depth_memory, None);
        self.depth_view = vk::ImageView::null();
        self.depth_image = vk::Image::null();
        self.depth_memory = vk::DeviceMemory::null();
        self.device.destroy_image_view(self.msaa_color_view, None);
        self.device.destroy_image(self.msaa_color_image, None);
        self.device.free_memory(self.msaa_color_memory, None);
        self.msaa_color_view = vk::ImageView::null();
        self.msaa_color_image = vk::Image::null();
        self.msaa_color_memory = vk::DeviceMemory::null();
        // See recreate_swapchain: failures after this point must not leave
        // destroyed handles or allow the next frame to acquire an image.
        self.device_lost = true;
        if let Some(image) = self.frame_copy_image.take() {
            self.device.destroy_image(image, None);
        }
        if let Some(memory) = self.frame_copy_memory.take() {
            self.device.free_memory(memory, None);
        }
        for s in self.render_finished.drain(..) {
            self.device.destroy_semaphore(s, None);
        }
        self.frame_copy_layout = vk::ImageLayout::UNDEFINED;
        self.surface = new_surface;
        log::info!(
            "[VULKAN] Creating swapchain: {}x{}",
            extent.width,
            extent.height
        );
        // This is the replacement window: publish it before building the
        // swapchain so the FSE pNext chain (hmonitor) and the foreground-retry
        // checks target the new HWND, as they did when the HWND was a local.
        self.platform.set_hwnd(hwnd);
        let created = self.platform.create_swapchain(
            &self.instance,
            &self.device,
            &self.swapchain_fn,
            &caps,
            new_surface,
            self.format,
            extent,
            &present_modes,
            present_mode,
            triple_buffer_enabled(),
        )?;
        self.swapchain = created.swapchain;
        self.swapchain_images = created.images;
        self.extent = extent;
        self.present_mode = created.present_mode;
        self.min_image_count = created.min_image_count;
        self.platform.set_fse_active(created.fse_active);
        self.window_size = (width, height);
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
                Err(e) => log::warn!("persistent frame copy replace failed: {e:#}"),
            }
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
        self.device_lost = false;
        log::info!(
            "window surface replaced: hwnd={hwnd:#x} {}x{}",
            extent.width,
            extent.height
        );
        Ok(())
    }
}
