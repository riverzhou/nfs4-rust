//! Non-Windows platform backend for the renderer (Linux and macOS).
//!
//! Only the macOS Vulkan loader/portability details differ here; the
//! window-system surface itself is created through SDL3.

use std::ffi::{CStr, CString};
use std::time::Duration;

use anyhow::Context;
use anyhow::Result;
use ash::vk;

use super::super::desired_swapchain_images;
use super::{create_basic_swapchain, CreatedSwapchain, SurfaceSource};

/// Non-Windows platforms use the OS scheduler directly.
pub(in crate::renderer) fn sleep_precise(d: Duration) {
    std::thread::sleep(d);
}

pub(in crate::renderer) fn load_vulkan_entry() -> Result<ash::Entry> {
    #[cfg(target_os = "macos")]
    {
        // On macOS the entry point lives in the bundled `libvulkan.1.dylib`
        // (LunarG SDK / KosmicKrisp), not in the default `libvulkan.dylib`
        // name that `Entry::load` assumes.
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

pub(in crate::renderer) struct Platform;

impl Platform {
    pub(in crate::renderer) fn new(_source: &SurfaceSource<'_>) -> Self {
        Self
    }

    /// macOS asks MoltenVK/loader for portability enumeration when available;
    /// Linux and other Unix targets need no extra instance extensions.
    pub(in crate::renderer) unsafe fn prepare_instance(
        &mut self,
        entry: &ash::Entry,
        extension_names: &mut Vec<CString>,
    ) -> vk::InstanceCreateFlags {
        #[cfg(not(target_os = "macos"))]
        let _ = (entry, extension_names);
        #[cfg(target_os = "macos")]
        {
            // KosmicKrisp is conformant and must not be forced through it, so
            // enable portability enumeration only if the loader advertises it.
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
                return vk::InstanceCreateFlags::ENUMERATE_PORTABILITY_KHR;
            }
        }
        vk::InstanceCreateFlags::empty()
    }

    pub(in crate::renderer) fn fse_instance(&self) -> bool {
        false
    }

    pub(in crate::renderer) fn fse_supported(&self) -> bool {
        false
    }

    pub(in crate::renderer) fn add_device_extensions(
        &mut self,
        _available: &[vk::ExtensionProperties],
        _device_exts: &mut Vec<&'static CStr>,
    ) -> bool {
        false
    }

    pub(in crate::renderer) unsafe fn probe_fse_request(
        &mut self,
        _entry: &ash::Entry,
        _instance: &ash::Instance,
        _physical: vk::PhysicalDevice,
        _surface: vk::SurfaceKHR,
        _requested_cfg: bool,
    ) {
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::renderer) unsafe fn create_swapchain(
        &mut self,
        _instance: &ash::Instance,
        _device: &ash::Device,
        swapchain_fn: &ash::khr::swapchain::Device,
        caps: &vk::SurfaceCapabilitiesKHR,
        surface: vk::SurfaceKHR,
        format: vk::Format,
        extent: vk::Extent2D,
        _present_modes: &[vk::PresentModeKHR],
        preferred_present_mode: vk::PresentModeKHR,
        triple: bool,
    ) -> Result<CreatedSwapchain> {
        let min_image_count = desired_swapchain_images(caps, preferred_present_mode, triple);
        create_basic_swapchain(
            swapchain_fn,
            caps,
            surface,
            min_image_count,
            format,
            preferred_present_mode,
            extent,
        )
    }

    pub(in crate::renderer) fn set_fse_active(&mut self, _active: bool) {}

    pub(in crate::renderer) unsafe fn release_fullscreen_exclusive(
        &mut self,
        _instance: &ash::Instance,
        _device: &ash::Device,
        _swapchain: vk::SwapchainKHR,
    ) {
    }

    pub(in crate::renderer) unsafe fn reacquire_fse_on_lost(
        &mut self,
        _instance: &ash::Instance,
        _device: &ash::Device,
        _swapchain: vk::SwapchainKHR,
    ) {
        log::warn!("full-screen exclusive mode lost; reacquiring");
    }
}

pub(in crate::renderer) unsafe fn recover_native_surface(
    _renderer: &mut super::super::Renderer,
) -> Result<bool> {
    Ok(false)
}
