//! Operating-system boundary for the Vulkan renderer.
//!
//! Everything that needs a native window handle, an OS-specific Vulkan
//! extension, or another OS API lives under this module.  The renderer and
//! its other submodules are platform-neutral and call the one compiled-in
//! `Platform` implementation selected below.

use std::ffi::CString;
#[cfg(not(feature = "sdl"))]
use std::marker::PhantomData;
use std::path::Path;

use anyhow::Result;
#[cfg(feature = "sdl")]
use anyhow::{anyhow, Context};
use ash::vk;

#[cfg(not(windows))]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(not(windows))]
pub(super) use unix::{load_vulkan_entry, recover_native_surface, sleep_precise, Platform};
#[cfg(windows)]
pub(super) use windows::{
    create_win32_surface, load_vulkan_entry, recover_native_surface, sleep_precise, Platform,
};

/// A swapchain created by the platform backend.
pub(super) struct CreatedSwapchain {
    pub(super) swapchain: vk::SwapchainKHR,
    pub(super) images: Vec<vk::Image>,
    pub(super) present_mode: vk::PresentModeKHR,
    pub(super) min_image_count: u32,
    /// True when the Windows exclusive-fullscreen mode is active.
    pub(super) fse_active: bool,
}

/// Where the Vulkan surface comes from.  SDL hides Linux/macOS native
/// window-system details; the retail host passes its Win32 HWND directly.
pub(super) enum SurfaceSource<'a> {
    #[cfg(feature = "sdl")]
    Sdl(&'a sdl3::video::Window),
    #[cfg(windows)]
    Win32(isize),
    #[cfg(not(feature = "sdl"))]
    _Marker(PhantomData<&'a ()>),
}

impl SurfaceSource<'_> {
    pub(super) fn instance_extensions(&self) -> Result<Vec<CString>> {
        match self {
            #[cfg(feature = "sdl")]
            Self::Sdl(window) => Ok(window
                .vulkan_instance_extensions()
                .context("SDL_Vulkan_GetInstanceExtensions")?
                .iter()
                .map(|s| CString::new(s.as_str()).unwrap())
                .collect()),
            #[cfg(windows)]
            Self::Win32(_) => Ok(vec![
                CString::new("VK_KHR_surface").unwrap(),
                CString::new("VK_KHR_win32_surface").unwrap(),
            ]),
            #[cfg(not(feature = "sdl"))]
            Self::_Marker(_) => unreachable!(),
        }
    }

    pub(super) unsafe fn create_surface(
        &self,
        entry: &ash::Entry,
        instance: &ash::Instance,
    ) -> Result<vk::SurfaceKHR> {
        #[cfg(not(windows))]
        let _ = entry;
        match self {
            #[cfg(feature = "sdl")]
            Self::Sdl(window) => window
                .vulkan_create_surface(instance.handle())
                .map_err(|e| anyhow!("SDL_Vulkan_CreateSurface: {e}")),
            #[cfg(windows)]
            Self::Win32(hwnd) => create_win32_surface(entry, instance, *hwnd),
            #[cfg(not(feature = "sdl"))]
            Self::_Marker(_) => unreachable!(),
        }
    }

    #[cfg(windows)]
    fn win32_hwnd(&self) -> isize {
        match self {
            Self::Win32(hwnd) => *hwnd,
            _ => 0,
        }
    }
}

/// Basic swapchain creation shared by the non-Windows platform backend.
pub(super) unsafe fn create_basic_swapchain(
    swapchain_fn: &ash::khr::swapchain::Device,
    caps: &vk::SurfaceCapabilitiesKHR,
    surface: vk::SurfaceKHR,
    min_image_count: u32,
    format: vk::Format,
    present_mode: vk::PresentModeKHR,
    extent: vk::Extent2D,
) -> Result<CreatedSwapchain> {
    let (swapchain, images) = super::helpers::create_swapchain(
        swapchain_fn,
        caps,
        surface,
        min_image_count,
        format,
        present_mode,
        extent,
    )?;
    Ok(CreatedSwapchain {
        swapchain,
        images,
        present_mode,
        min_image_count,
        fse_active: false,
    })
}

/// Atomically replace `path` with `tmp` (the pipeline cache owns the call).
#[cfg(windows)]
pub(crate) fn replace_file(tmp: &Path, path: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn MoveFileExW(existing: *const u16, new: *const u16, flags: u32) -> i32;
    }
    let from: Vec<u16> = tmp.as_os_str().encode_wide().chain(Some(0)).collect();
    let to: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    // MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH
    if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), 1 | 8) } == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

/// Atomically replace `path` with `tmp`.
#[cfg(not(windows))]
pub(crate) fn replace_file(tmp: &Path, path: &Path) -> std::io::Result<()> {
    std::fs::rename(tmp, path)
}
