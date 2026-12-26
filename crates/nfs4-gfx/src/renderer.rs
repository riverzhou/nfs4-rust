// Headless no-SDL, non-Windows builds (tools/32-bit-driver core) never
// construct Renderer: its SDL/Windows window entry points are intentionally
// unused there. This allowance is scoped to the renderer module tree only.
#![cfg_attr(
    all(not(feature = "sdl"), not(windows)),
    allow(
        dead_code,
        unused_variables,
        unused_mut,
        unreachable_code,
        unused_assignments
    )
)]
//! Vulkan backend for the NFS4 THRASH driver.
//!
//! The renderer is deliberately close to the capabilities of the 1999 Direct3D
//! 6/7 renderer that the original game shipped with:
//!
//! * one window / one swapchain,
//! * transformed vertices (`RVX`) with a diffuse colour and one texture stage,
//! * a depth buffer, alpha blending and a flat clear,
//! * textures uploaded from the game's FSH bitmaps,
//! * no shader permutations: one pipeline for 3D, one for UI.
//!
//! Everything above this layer (the THRASH state machine, batching, texture
//! cache) lives in [`crate::thrash`].

use std::ffi::{c_char, CStr, CString};
use std::mem::size_of;
use std::path::PathBuf;

use anyhow::{anyhow, Context, Result};

#[cfg(windows)]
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
#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn MonitorFromWindow(hwnd: isize, flags: u32) -> isize;
    fn GetForegroundWindow() -> isize;
    fn IsWindowVisible(hwnd: isize) -> i32;
    fn IsIconic(hwnd: isize) -> i32;
}
use ash::vk;

use crate::thrash::Rvx;

static DRAWS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Retail 0x10007A70 uses a high-resolution waitable timer for mode/FPS
/// pacing; std::thread::sleep on Windows has ~15.6ms granularity.
fn sleep_precise(d: std::time::Duration) {
    #[cfg(windows)]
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
#[cfg(windows)]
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

/// Retail 0x1002F820/0x1003D590 uses one main command buffer, one frame
/// fence and one acquire semaphore (0x1002E470 logs "acquire=1
/// present=<image count>"); keeping one frame in flight makes the semaphore
/// reuse valid and matches retail's submission/fence model.
const MAX_FRAMES_IN_FLIGHT: usize = 1;
/// Retail 0x1002C360/0x10033AC0 texture reuse cache: up to 512 entries /8 MiB.
const TEXTURE_CACHE_MAX_ENTRIES: usize = 512;
const TEXTURE_CACHE_MAX_BYTES: u64 = 8 * 1024 * 1024;
const VERTEX_BUFFER_SIZE: u64 = 32 * 1024 * 1024;
const INDEX_BUFFER_SIZE: u64 = 8 * 1024 * 1024;
/// 48 bytes: viewport.xy + pad + tint.rgba + params.xyzw (x = depth bias), delivered through a dynamically
/// offset uniform buffer (WGSL has no push-constant address space).
const UNIFORM_DATA_SIZE: u64 = 96;

/// CPU mirror of `struct Push` in `shaders/thrash.wgsl`.
///
/// Keeping this as one `#[repr(C)]` POD instead of scattered offset writes
/// makes the 96-byte layout explicit and checkable at compile time.  The WGSL
/// field order/offsets are: viewport(8), pad(8), tint(16), params(16),
/// fog_color(16), fog_params(16), flags(4), one(4), fog_depth(8).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct PushUniform {
    viewport: [f32; 2],
    _pad: [f32; 2],
    tint: [f32; 4],
    params: [f32; 4],
    fog_color: [f32; 4],
    fog_params: [f32; 4],
    flags: u32,
    one: f32,
    fog_depth: [f32; 2],
}

const _: () = {
    assert!(std::mem::size_of::<PushUniform>() == UNIFORM_DATA_SIZE as usize);
    assert!(std::mem::align_of::<PushUniform>() == 4);
};

/// Highest visual standard: 4x MSAA on the scene pass.

/// Retail 0x1002E030(0/1): the first use of an overlay layer in a frame uses
/// loadOp=CLEAR (UNDEFINED -> SHADER_READ_ONLY_OPTIMAL); a later re-entry into
/// the same layer uses loadOp=LOAD (SHADER_READ_ONLY_OPTIMAL -> ...).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OverlayLayerPassMode {
    Clear,
    Load,
}

/// Current command-buffer render pass state.  Split overlay transitions are
/// driven by `begin_overlay_hud` / `switch_overlay_layer` / `composite_overlay`
/// (retail 0x10029E80 / 0x1002A130 / 0x1002A3A0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RenderPassPhase {
    Closed,
    Main,
    Overlay(u8),
    Composite,
}

/// Pure frame-local overlay layer selection state (retail byte_1009460C /
/// byte_1009463C / byte_110D7DAE / byte_110D7DDC).
#[derive(Clone, Debug, PartialEq, Eq)]
struct OverlayFrameState {
    initialized: [bool; 2],
    active: bool,
    current_layer: u8,
    layer1_used: bool,
}

impl Default for OverlayFrameState {
    fn default() -> Self {
        Self {
            initialized: [false, false],
            active: false,
            current_layer: 0,
            layer1_used: false,
        }
    }
}

impl OverlayFrameState {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn enter_layer(&mut self, layer: u8) -> OverlayLayerPassMode {
        let idx = if layer == 1 { 0 } else { 1 };
        let mode = overlay_layer_pass_mode(self.initialized[idx]);
        if !self.initialized[idx] {
            self.initialized[idx] = true;
        }
        self.active = true;
        self.current_layer = layer;
        if layer == 1 {
            self.layer1_used = true;
        }
        mode
    }

    fn finish_composite(&mut self) {
        self.active = false;
        self.current_layer = 0;
        self.layer1_used = false;
    }
}

fn overlay_layer_pass_mode(initialized: bool) -> OverlayLayerPassMode {
    if initialized {
        OverlayLayerPassMode::Load
    } else {
        OverlayLayerPassMode::Clear
    }
}

/// Retail 0x1002A3A0: layer1 is composited only when byte_110D7DDC is set;
/// layer2 is always composited and comes after layer1.
fn overlay_composite_layers(layer1_used: bool) -> &'static [u8] {
    if layer1_used {
        &[1, 2]
    } else {
        &[2]
    }
}

/// Pure completion plan so the state machine can be tested without a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OverlayCompletionPlan {
    end_open_pass: bool,
    run_composite_pass: bool,
    draw_layers: bool,
    draw_layer1: bool,
}

fn plan_overlay_completion(phase: RenderPassPhase, layer1_used: bool) -> OverlayCompletionPlan {
    match phase {
        RenderPassPhase::Closed => OverlayCompletionPlan {
            end_open_pass: false,
            run_composite_pass: false,
            draw_layers: false,
            draw_layer1: false,
        },
        RenderPassPhase::Main => OverlayCompletionPlan {
            end_open_pass: true,
            run_composite_pass: true,
            draw_layers: false,
            draw_layer1: false,
        },
        RenderPassPhase::Overlay(_) => OverlayCompletionPlan {
            end_open_pass: true,
            run_composite_pass: true,
            draw_layers: true,
            draw_layer1: layer1_used,
        },
        RenderPassPhase::Composite => OverlayCompletionPlan {
            end_open_pass: true,
            run_composite_pass: false,
            draw_layers: false,
            draw_layer1: false,
        },
    }
}

struct OverlayLayer {
    image: vk::Image,
    memory: vk::DeviceMemory,
    view: vk::ImageView,
    framebuffer: vk::Framebuffer,
    descriptor: vk::DescriptorSet,
}

static ANISOTROPY_ENABLED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
/// `[Display] AnisotropicFiltering` mapped to retail's level (0=1x, 1=2x,
/// 2=4x, 3=8x, 4=16x).  Retail defaults to 4 (16x).
static ANISOTROPY_LEVEL: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(4);
/// Raw `[Display] AnisotropicFiltering` value for the retail log line
/// `[QUALITY] anisotropic filtering=%u level=%d ...` (0x100238B0).
static ANISOTROPY_RAW_LEVEL: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(4);
/// `[Display] AntiAliasing`: 0/1/2/>=3 -> 1/2/4/8 samples.  Retail defaults to
/// 4x when the key is absent.
static MSAA_REQUEST: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(4);
/// Raw `[Display] AntiAliasing` value for the retail log line
/// `[QUALITY] MSAA=%ux level=%d ...` (0x1002CF10).
static MSAA_LEVEL: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(2);
// The HUD alone issues a draw per label, tick and glyph run, and the scene over a
// thousand batches; 4096 was exhausted and later draws - the bottom half of the
// position list among them - were silently dropped every frame.
const MAX_DRAWS_PER_FRAME: u32 = 16384;

/// Retail `sub_1002C1C0`: mip levels are only generated when both dimensions
/// are larger than 64 (and the format supports linear blit); otherwise the
/// image has a single level.  The chain halves each dimension until 1x1.
fn retail_mip_levels(width: u32, height: u32) -> u32 {
    if width <= 64 || height <= 64 {
        return 1;
    }
    let (mut w, mut h) = (width, height);
    let mut levels = 1u32;
    while w > 1 || h > 1 {
        w = (w >> 1).max(1);
        h = (h >> 1).max(1);
        levels += 1;
    }
    levels
}

/// Retail `0x100249E0` presentation mode selection:
/// - default (uncapped off): FIFO;
/// - uncapped on: MAILBOX if available, else IMMEDIATE, else FIFO.
fn choose_present_mode(modes: &[vk::PresentModeKHR], prefer_uncapped: bool) -> vk::PresentModeKHR {
    if prefer_uncapped {
        for wanted in [
            vk::PresentModeKHR::MAILBOX,
            vk::PresentModeKHR::IMMEDIATE,
            vk::PresentModeKHR::FIFO,
        ] {
            if modes.contains(&wanted) {
                return wanted;
            }
        }
    } else if modes.contains(&vk::PresentModeKHR::FIFO) {
        return vk::PresentModeKHR::FIFO;
    }
    modes.first().copied().unwrap_or(vk::PresentModeKHR::FIFO)
}

/// Retail swapchain minImageCount calculation (0x100249E0):
/// base is 3 when the chosen mode is MAILBOX/IMMEDIATE, else 2; surface
/// min/max are respected; triple buffering adds one and clamps to max.
/// Retail 0x100249E0 FSE alternate present-mode retry: when the selected
/// mode is MAILBOX and IMMEDIATE is available (or vice versa), retry FSE with
/// the other mode before falling back to the borderless swapchain.
// Only the Windows FSE retry calls this in production; tests cover the
// selection logic on every host.
#[cfg_attr(not(windows), allow(dead_code))]
fn alternate_present_mode(
    current: vk::PresentModeKHR,
    modes: &[vk::PresentModeKHR],
) -> Option<vk::PresentModeKHR> {
    match current {
        vk::PresentModeKHR::MAILBOX if modes.contains(&vk::PresentModeKHR::IMMEDIATE) => {
            Some(vk::PresentModeKHR::IMMEDIATE)
        }
        vk::PresentModeKHR::IMMEDIATE if modes.contains(&vk::PresentModeKHR::MAILBOX) => {
            Some(vk::PresentModeKHR::MAILBOX)
        }
        _ => None,
    }
}

struct CreatedSwapchain {
    swapchain: vk::SwapchainKHR,
    images: Vec<vk::Image>,
    present_mode: vk::PresentModeKHR,
    min_image_count: u32,
    fse_active: bool,
}

/// Create a swapchain with the selected present mode; when exclusive
/// fullscreen was requested, try retail 0x100249E0's alternate MAILBOX <->
/// IMMEDIATE retry, then fall back to a borderless swapchain without the FSE
/// pNext chain.
#[allow(clippy::too_many_arguments)]
// On non-Windows the FSE retry block is compiled out, leaving these
// bindings read-only; keep one cross-platform swapchain path.
#[cfg_attr(not(windows), allow(unused_mut))]
unsafe fn create_swapchain_with_fse_retry(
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
    fse_requested: bool,
    fse_hwnd: isize,
) -> Result<CreatedSwapchain> {
    let mut present_mode = preferred_present_mode;
    let mut min_image_count = desired_swapchain_images(caps, present_mode, triple);
    let create_fse_hwnd = if fse_requested { fse_hwnd } else { 0 };
    let (mut swapchain, mut images) = create_swapchain(
        swapchain_fn,
        caps,
        surface,
        min_image_count,
        format,
        present_mode,
        extent,
        create_fse_hwnd,
    )?;
    let mut fse_active = false;
    #[cfg(windows)]
    if fse_requested && fse_hwnd != 0 {
        fse_active = acquire_fse_with_retry(instance, device, swapchain, fse_hwnd);
        if !fse_active {
            let recreate_borderless =
                |present_mode: vk::PresentModeKHR,
                 swapchain: vk::SwapchainKHR|
                 -> Result<(vk::SwapchainKHR, Vec<vk::Image>, u32)> {
                    let fallback_count = desired_swapchain_images(caps, present_mode, triple);
                    swapchain_fn.destroy_swapchain(swapchain, None);
                    let (s3, i3) = create_swapchain(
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
                let (s2, i2) = create_swapchain(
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
    #[cfg(not(windows))]
    {
        let _ = (instance, device, present_modes, fse_requested, fse_hwnd);
    }
    Ok(CreatedSwapchain {
        swapchain,
        images,
        present_mode,
        min_image_count,
        fse_active,
    })
}

fn desired_swapchain_images(
    caps: &vk::SurfaceCapabilitiesKHR,
    present_mode: vk::PresentModeKHR,
    triple: bool,
) -> u32 {
    let mut base = if matches!(
        present_mode,
        vk::PresentModeKHR::MAILBOX | vk::PresentModeKHR::IMMEDIATE
    ) {
        3
    } else {
        2
    };
    if caps.max_image_count == 1 {
        base = 1;
    }
    if caps.min_image_count > base {
        base = caps.min_image_count;
    }
    let mut n = base + u32::from(triple);
    if caps.max_image_count != 0 && n > caps.max_image_count {
        n = caps.max_image_count;
    }
    n
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextureId(pub u32);

struct Texture {
    image: vk::Image,
    memory: vk::DeviceMemory,
    view: vk::ImageView,
    descriptor: vk::DescriptorSet,
    width: u32,
    height: u32,
    /// True after THRASH_tfree destroyed the Vulkan image; the slot remains
    /// so TextureId indices stay stable.
    dead: bool,
}

/// Handles created while building a texture; on error they are destroyed
/// before returning instead of leaking until process exit.
struct TextureCleanup {
    image: vk::Image,
    memory: vk::DeviceMemory,
    view: vk::ImageView,
    descriptor: vk::DescriptorSet,
}

impl TextureCleanup {
    fn new() -> Self {
        Self {
            image: vk::Image::null(),
            memory: vk::DeviceMemory::null(),
            view: vk::ImageView::null(),
            descriptor: vk::DescriptorSet::null(),
        }
    }

    unsafe fn destroy(self, device: &ash::Device, pool: vk::DescriptorPool) {
        if self.descriptor != vk::DescriptorSet::null() {
            let sets = [self.descriptor];
            let _ = device.free_descriptor_sets(pool, &sets);
        }
        if self.view != vk::ImageView::null() {
            device.destroy_image_view(self.view, None);
        }
        if self.image != vk::Image::null() {
            device.destroy_image(self.image, None);
        }
        if self.memory != vk::DeviceMemory::null() {
            device.free_memory(self.memory, None);
        }
    }
}

struct Buffer {
    buffer: vk::Buffer,
    memory: vk::DeviceMemory,
    size: u64,
    mapped: *mut u8,
}

// Safety: the mapped pointer is owned by the allocation; Renderer is not Sync.
unsafe impl Send for Buffer {}

impl Buffer {
    fn new(
        instance: &ash::Instance,
        device: &ash::Device,
        physical: vk::PhysicalDevice,
        size: u64,
        usage: vk::BufferUsageFlags,
        memory_properties: &vk::PhysicalDeviceMemoryProperties,
    ) -> Result<Self> {
        let info = vk::BufferCreateInfo::default()
            .size(size)
            .usage(usage)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);
        let buffer = unsafe { device.create_buffer(&info, None) }?;
        let req = unsafe { device.get_buffer_memory_requirements(buffer) };
        let memory = allocate_memory(
            instance,
            device,
            physical,
            &req,
            memory_properties,
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
        )?;
        unsafe { device.bind_buffer_memory(buffer, memory, 0) }?;
        let mapped =
            unsafe { device.map_memory(memory, 0, size, vk::MemoryMapFlags::empty()) }? as *mut u8;
        Ok(Self {
            buffer,
            memory,
            size,
            mapped,
        })
    }

    fn destroy(&self, device: &ash::Device) {
        unsafe {
            device.unmap_memory(self.memory);
            device.destroy_buffer(self.buffer, None);
            device.free_memory(self.memory, None);
        }
    }
}

fn allocate_memory(
    instance: &ash::Instance,
    device: &ash::Device,
    _physical: vk::PhysicalDevice,
    req: &vk::MemoryRequirements,
    props: &vk::PhysicalDeviceMemoryProperties,
    wanted: vk::MemoryPropertyFlags,
) -> Result<vk::DeviceMemory> {
    let _ = instance;
    let idx = (0..props.memory_type_count)
        .find(|&i| {
            req.memory_type_bits & (1 << i) != 0
                && props.memory_types[i as usize]
                    .property_flags
                    .contains(wanted)
        })
        // Retail 0x1002ACA0 returns 0 when no memory type matches
        // memoryTypeBits/wanted flags; callers still pass that 0 to
        // vkAllocateMemory.  Keep the same behavior (and log it) rather than
        // aborting resource creation early.
        .unwrap_or_else(|| {
            log::warn!(
                "no Vulkan memory type matches bits={:#x} wanted={:#x}; using index 0 (retail fallback)",
                req.memory_type_bits,
                wanted.as_raw()
            );
            0
        });
    let info = vk::MemoryAllocateInfo::default()
        .allocation_size(req.size)
        .memory_type_index(idx);
    Ok(unsafe { device.allocate_memory(&info, None) }?)
}

const UPLOAD_SLOT_COUNT: usize = 8;
const UPLOAD_SLOT_SIZE: u64 = 2048 * 1024;

struct UploadSlot {
    cb: vk::CommandBuffer,
    fence: vk::Fence,
    in_flight: bool,
}

/// Record one partial-upload copy: SHADER_READ_ONLY -> TRANSFER_DST, copy the
/// source rectangle into mip 0, then back to SHADER_READ_ONLY.
#[allow(clippy::too_many_arguments)]
unsafe fn record_rect_upload_commands(
    device: &ash::Device,
    cb: vk::CommandBuffer,
    src_buffer: vk::Buffer,
    src_offset: u64,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    image: vk::Image,
) {
    let range = vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .level_count(1)
        .layer_count(1);
    let to_dst = vk::ImageMemoryBarrier::default()
        .old_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
        .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(range)
        .src_access_mask(vk::AccessFlags::SHADER_READ | vk::AccessFlags::TRANSFER_WRITE)
        .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE);
    device.cmd_pipeline_barrier(
        cb,
        vk::PipelineStageFlags::FRAGMENT_SHADER | vk::PipelineStageFlags::TRANSFER,
        vk::PipelineStageFlags::TRANSFER,
        vk::DependencyFlags::empty(),
        &[],
        &[],
        &[to_dst],
    );
    let region = vk::BufferImageCopy::default()
        .buffer_offset(src_offset)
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
            x: x as i32,
            y: y as i32,
            z: 0,
        })
        .image_extent(vk::Extent3D {
            width,
            height,
            depth: 1,
        });
    device.cmd_copy_buffer_to_image(
        cb,
        src_buffer,
        image,
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
        &[region],
    );
    let to_shader = vk::ImageMemoryBarrier::default()
        .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
        .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(range)
        .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
        .dst_access_mask(vk::AccessFlags::SHADER_READ);
    device.cmd_pipeline_barrier(
        cb,
        vk::PipelineStageFlags::TRANSFER,
        vk::PipelineStageFlags::FRAGMENT_SHADER,
        vk::DependencyFlags::empty(),
        &[],
        &[],
        &[to_shader],
    );
}

/// One queued texture upload; recorded at the start of the next frame.
/// Record barrier + buffer->image copy + generated mip chain + transition to
/// SHADER_READ_ONLY for one upload job (8-slot upload ring).
unsafe fn record_upload_commands(
    device: &ash::Device,
    cb: vk::CommandBuffer,
    src_buffer: vk::Buffer,
    offset: u64,
    width: u32,
    height: u32,
    image: vk::Image,
    first_use: bool,
) -> Result<()> {
    let range = vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .level_count(1)
        .layer_count(1);
    let old_layout = if first_use {
        vk::ImageLayout::UNDEFINED
    } else {
        vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL
    };
    let src_access = if first_use {
        vk::AccessFlags::empty()
    } else {
        vk::AccessFlags::SHADER_READ | vk::AccessFlags::TRANSFER_WRITE
    };
    let src_stage = if first_use {
        vk::PipelineStageFlags::TOP_OF_PIPE
    } else {
        vk::PipelineStageFlags::FRAGMENT_SHADER | vk::PipelineStageFlags::TRANSFER
    };
    let barrier = vk::ImageMemoryBarrier::default()
        .old_layout(old_layout)
        .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(range)
        .src_access_mask(src_access)
        .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE);
    device.cmd_pipeline_barrier(
        cb,
        src_stage,
        vk::PipelineStageFlags::TRANSFER,
        vk::DependencyFlags::empty(),
        &[],
        &[],
        &[barrier],
    );
    let region = vk::BufferImageCopy::default()
        .buffer_offset(offset)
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
            width,
            height,
            depth: 1,
        });
    device.cmd_copy_buffer_to_image(
        cb,
        src_buffer,
        image,
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
        &[region],
    );
    // mip0 must move to TRANSFER_SRC before the blit chain can sample it and
    // before the final all-levels barrier declares oldLayout=TRANSFER_SRC.
    // (The previous refactor dropped this transition, leaving mip0 in
    // TRANSFER_DST and every mip-chain upload violating the image layout.)
    transition_range(
        device,
        cb,
        image,
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
        vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
        0,
        1,
    );
    let levels = retail_mip_levels(width, height);
    let mut mip = 1u32;
    while mip < levels {
        // On reuse (update_texture / cache) the upper mips are already in
        // SHADER_READ_ONLY from the previous upload; only the first upload sees
        // UNDEFINED storage. Using UNDEFINED unconditionally discards their
        // contents and produces an invalid oldLayout transition.
        let mip_src_layout = if first_use {
            vk::ImageLayout::UNDEFINED
        } else {
            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL
        };
        let mip_src_stage = if first_use {
            vk::PipelineStageFlags::TOP_OF_PIPE
        } else {
            vk::PipelineStageFlags::FRAGMENT_SHADER | vk::PipelineStageFlags::TRANSFER
        };
        let mip_src_access = if first_use {
            vk::AccessFlags::empty()
        } else {
            vk::AccessFlags::SHADER_READ | vk::AccessFlags::TRANSFER_WRITE
        };
        let mip_barrier = vk::ImageMemoryBarrier::default()
            .old_layout(mip_src_layout)
            .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(image)
            .subresource_range(
                vk::ImageSubresourceRange::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .base_mip_level(mip)
                    .level_count(1)
                    .base_array_layer(0)
                    .layer_count(1),
            )
            .src_access_mask(mip_src_access)
            .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE);
        device.cmd_pipeline_barrier(
            cb,
            mip_src_stage,
            vk::PipelineStageFlags::TRANSFER,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[mip_barrier],
        );
        let sw = (width >> (mip - 1)).max(1) as i32;
        let sh = (height >> (mip - 1)).max(1) as i32;
        let dw = (width >> mip).max(1) as i32;
        let dh = (height >> mip).max(1) as i32;
        let blit = vk::ImageBlit::default()
            .src_subresource(
                vk::ImageSubresourceLayers::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .mip_level(mip - 1)
                    .base_array_layer(0)
                    .layer_count(1),
            )
            .src_offsets([
                vk::Offset3D { x: 0, y: 0, z: 0 },
                vk::Offset3D { x: sw, y: sh, z: 1 },
            ])
            .dst_subresource(
                vk::ImageSubresourceLayers::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .mip_level(mip)
                    .base_array_layer(0)
                    .layer_count(1),
            )
            .dst_offsets([
                vk::Offset3D { x: 0, y: 0, z: 0 },
                vk::Offset3D { x: dw, y: dh, z: 1 },
            ]);
        device.cmd_blit_image(
            cb,
            image,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            image,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            &[blit],
            vk::Filter::LINEAR,
        );
        transition_range(
            device,
            cb,
            image,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            mip,
            1,
        );
        mip += 1;
    }
    let all_levels = vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .base_mip_level(0)
        .level_count(levels)
        .base_array_layer(0)
        .layer_count(1);
    let to_shader = vk::ImageMemoryBarrier::default()
        .old_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL)
        .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(all_levels)
        .src_access_mask(vk::AccessFlags::TRANSFER_WRITE | vk::AccessFlags::TRANSFER_READ)
        .dst_access_mask(vk::AccessFlags::SHADER_READ);
    device.cmd_pipeline_barrier(
        cb,
        vk::PipelineStageFlags::TRANSFER,
        vk::PipelineStageFlags::FRAGMENT_SHADER,
        vk::DependencyFlags::empty(),
        &[],
        &[],
        &[to_shader],
    );
    Ok(())
}

pub struct Renderer {
    _entry: ash::Entry,
    pub instance: ash::Instance,
    pub surface: vk::SurfaceKHR,
    surface_fn: ash::khr::surface::Instance,
    pub physical: vk::PhysicalDevice,
    pub device: ash::Device,
    pub queue: vk::Queue,
    pub queue_family: u32,
    pipeline_cache: vk::PipelineCache,
    pipeline_cache_path: Option<PathBuf>,
    swapchain_fn: ash::khr::swapchain::Device,
    pub swapchain: vk::SwapchainKHR,
    #[cfg(windows)]
    hwnd: isize,
    /// Set during init; read only by the Windows full-screen-exclusive path.
    #[cfg_attr(not(windows), allow(dead_code))]
    fse_supported: bool,
    fse_active: bool,
    swapchain_images: Vec<vk::Image>,
    swapchain_views: Vec<vk::ImageView>,
    pub format: vk::Format,
    present_mode: vk::PresentModeKHR,
    pub extent: vk::Extent2D,
    render_pass: vk::RenderPass,
    pipeline_layout: vk::PipelineLayout,
    pipelines: std::collections::HashMap<crate::thrash::ViewStateKey, vk::Pipeline>,
    view_key: crate::thrash::ViewStateKey,
    depth_image: vk::Image,
    depth_memory: vk::DeviceMemory,
    depth_view: vk::ImageView,
    sample_count: vk::SampleCountFlags,
    msaa_color_image: vk::Image,
    msaa_color_memory: vk::DeviceMemory,
    msaa_color_view: vk::ImageView,
    framebuffers: Vec<vk::Framebuffer>,
    command_pool: vk::CommandPool,
    command_buffers: Vec<vk::CommandBuffer>,
    image_available: Vec<vk::Semaphore>,
    render_finished: Vec<vk::Semaphore>,
    in_flight: Vec<vk::Fence>,
    frame: usize,
    pub frame_index: u64,
    /// One vertex/index buffer per frame in flight: the GPU may still be
    /// reading the previous frame's buffer, so sharing a single buffer would
    /// overwrite in-use vertices and show up as stray triangles.
    vertex_buffers: Vec<Buffer>,
    index_buffers: Vec<Buffer>,
    vertex_cursor: u64,
    index_cursor: u64,
    /// Expanded buffers from an overflow frame; kept alive until the next
    /// frame fence wait (retail 0x1002CD50 "Vertex storage expanded...").
    retired_vertex_buffers: Vec<Buffer>,
    retired_index_buffers: Vec<Buffer>,
    vertex_bind_dirty: bool,
    index_bind_dirty: bool,
    uploaded_images: std::collections::HashSet<vk::Image>,
    /// Images whose upload has been recorded and are in SHADER_READ_ONLY.
    ready_images: std::collections::HashSet<vk::Image>,
    upload_buffer: Buffer,
    /// Retail 0x1002C830/0x10033AC0 8-slot upload ring (2 MiB each): each
    /// slot has its own command buffer + fence and is reused only after its
    /// fence signals.
    upload_slots: Vec<UploadSlot>,
    next_upload_slot: usize,
    descriptor_pool: vk::DescriptorPool,
    descriptor_layout: vk::DescriptorSetLayout,
    uniform_buffer: Buffer,
    uniform_cursor: u64,
    uniform_stride: u64,
    default_sampler: vk::Sampler,
    point_sampler: vk::Sampler,
    repeat_sampler: vk::Sampler,
    point_repeat_sampler: vk::Sampler,
    /// Lazily created descriptor sets that bind `point_sampler`.
    point_descriptors: std::collections::HashMap<u32, vk::DescriptorSet>,
    /// Lazily created descriptor sets that bind the repeat samplers; key is
    /// (texture id, point_filter).
    repeat_descriptors: std::collections::HashMap<(u32, bool), vk::DescriptorSet>,
    use_point: bool,
    use_repeat: bool,
    textures: Vec<Texture>,
    /// Recently freed textures kept for same-dimension reuse (retail 0x100338D0/
    /// 0x10033AC0). Resources are retained (GPU idle) and re-uploaded on reuse.
    texture_cache: Vec<Texture>,
    white_texture: TextureId,
    pub clear_color: [f32; 4],
    pub draw_calls: u32,
    pub triangles: u32,
    recreate: bool,
    acquire_suboptimal: bool,
    device_lost: bool,
    current_pipeline: Option<bool>,
    min_image_count: u32,
    current_image: usize,
    capture_path: Option<PathBuf>,
    readback: bool,
    last_frame: Vec<u8>,
    last_frame_size: (u32, u32),
    scissor: Option<vk::Rect2D>,
    /// Race HUD "vertex-fit" area (retail xmmword_11095AFC): when set, the
    /// overlay layer-2 (HUD) viewport/scissor is this centred 4:3 rect instead
    /// of the full logical screen (retail 0x1002A930 -> 0x10029E80 ->
    /// 0x10029DA0).  Without it the 4:3 HUD is stretched across 16:9.
    hud_fit_rect: Option<vk::Rect2D>,
    /// Diagnostics: draw ranges issued into overlay layers 1/2 and into the
    /// layer-2 HUD-fit viewport.
    overlay_draw_counts: [u32; 2],
    hud_fit_draws: u32,
    logical: vk::Rect2D,
    viewport_dirty: bool,
    /// Whether `begin_frame` clears the colour/depth attachments.
    clear_enabled: bool,
    /// Snapshot of a frame the game wants kept on screen (the load-slide card).
    freeze_tex: Option<TextureId>,
    freeze_request: bool,
    freeze_auto: bool,
    freeze_best: u32,
    freeze_attempts: u32,
    freeze_ready: bool,
    /// Persistent copy of the last presented frame (retail 0x1002AE80 /
    /// 0x1002B490), used by readrect/screenshot without stalling every frame.
    frame_copy_image: Option<vk::Image>,
    frame_copy_memory: Option<vk::DeviceMemory>,
    frame_copy_extent: vk::Extent2D,
    frame_copy_layout: vk::ImageLayout,
    frame_copy_format: vk::Format,
    swapchain_transfer_src: bool,
    /// Target/deadline baseline for FPSLimit/mode1 pacing (retail
    /// qword_110A5150/qword_110CF758): the next deadline is base+period while
    /// now is within 5 periods, otherwise pacing resynchronizes to now.
    pace_base: Option<std::time::Instant>,
    pub window_size: (u32, u32),
    // Keep the surface creation extension list alive for the instance.
    _extensions: Vec<CString>,
    /// NDC depth bias applied to subsequent draws (THRASH state 24).
    depth_bias: f32,
    /// Round381 retail pipeline448 dynamic Vulkan depth bias, issued with
    /// vkCmdSetDepthBias before each draw (constant factor, slope factor, clamp).
    depth_bias_constant: f32,
    depth_bias_slope: f32,
    depth_bias_clamp: f32,
    gamma: f32,
    alpha_func: u32,
    alpha_reference: f32,
    fog_mode: u32,
    fog_density: f32,
    fog_near: f32,
    fog_far: f32,
    fog_depth_near: f32,
    fog_depth_far: f32,
    fog_color: [f32; 3],
    /// Retail shader flag bits (perspective UV, alpha test, black key, ...).
    flags: u32,
    // ---- Split race overlay/HUD infrastructure (retail 0x1002E5E0) ----
    overlay_layer_clear_pass: vk::RenderPass,
    overlay_layer_load_pass: vk::RenderPass,
    overlay_composite_pass: vk::RenderPass,
    overlay_descriptor_layout: vk::DescriptorSetLayout,
    overlay_descriptor_pool: vk::DescriptorPool,
    overlay_sampler: vk::Sampler,
    overlay_composite_layout: vk::PipelineLayout,
    overlay_composite_pipeline: vk::Pipeline,
    overlay_pipelines: std::collections::HashMap<crate::thrash::ViewStateKey, vk::Pipeline>,
    overlay_layers: Vec<OverlayLayer>,
    overlay_composite_framebuffers: Vec<vk::Framebuffer>,
    overlay_state: OverlayFrameState,
    render_pass_phase: RenderPassPhase,
    /// Round 736 debug probe: per-sample MSAA depth readback (compute shader).
    depth_dump: Option<DepthDump>,
    depth_dump_recorded: bool,
    depth_dump_written: bool,
}

/// Round 736: state for the env-gated (`NFS4_MSAA_DEPTH_DUMP=<path>`) compute
/// probe that reads every sample of the main pass depth attachment.
struct DepthDump {
    pipeline: vk::Pipeline,
    layout: vk::PipelineLayout,
    set_layout: vk::DescriptorSetLayout,
    pool: vk::DescriptorPool,
    set: vk::DescriptorSet,
    buffer: vk::Buffer,
    memory: vk::DeviceMemory,
    bytes: u64,
    color_buffer: vk::Buffer,
    color_memory: vk::DeviceMemory,
    color_bytes: u64,
    path: std::path::PathBuf,
}

/// Partially-created depth-dump resources, cleaned up if any creation step
/// fails.  Handles are null-initialised; `destroy` checks each before use.
struct DepthDumpCleanup {
    pipeline: vk::Pipeline,
    layout: vk::PipelineLayout,
    set_layout: vk::DescriptorSetLayout,
    pool: vk::DescriptorPool,
    buffer: vk::Buffer,
    memory: vk::DeviceMemory,
    color_buffer: vk::Buffer,
    color_memory: vk::DeviceMemory,
}

impl DepthDumpCleanup {
    fn new() -> Self {
        Self {
            pipeline: vk::Pipeline::null(),
            layout: vk::PipelineLayout::null(),
            set_layout: vk::DescriptorSetLayout::null(),
            pool: vk::DescriptorPool::null(),
            buffer: vk::Buffer::null(),
            memory: vk::DeviceMemory::null(),
            color_buffer: vk::Buffer::null(),
            color_memory: vk::DeviceMemory::null(),
        }
    }

    unsafe fn destroy(self, device: &ash::Device) {
        if self.pipeline != vk::Pipeline::null() {
            device.destroy_pipeline(self.pipeline, None);
        }
        if self.layout != vk::PipelineLayout::null() {
            device.destroy_pipeline_layout(self.layout, None);
        }
        if self.pool != vk::DescriptorPool::null() {
            device.destroy_descriptor_pool(self.pool, None);
        }
        if self.set_layout != vk::DescriptorSetLayout::null() {
            device.destroy_descriptor_set_layout(self.set_layout, None);
        }
        if self.buffer != vk::Buffer::null() {
            device.destroy_buffer(self.buffer, None);
        }
        if self.memory != vk::DeviceMemory::null() {
            device.free_memory(self.memory, None);
        }
        if self.color_buffer != vk::Buffer::null() {
            device.destroy_buffer(self.color_buffer, None);
        }
        if self.color_memory != vk::DeviceMemory::null() {
            device.free_memory(self.color_memory, None);
        }
    }
}

const DEPTH_DUMP_W: u32 = 352;
const DEPTH_DUMP_H: u32 = 80;

fn depth_dump_requested() -> bool {
    std::env::var_os("NFS4_MSAA_DEPTH_DUMP").is_some()
}

/// The probe shader reads exactly eight samples; do not create sampled/store
/// images for other MSAA counts (the env alone is not sufficient).
fn depth_dump_enabled_for(samples: vk::SampleCountFlags) -> bool {
    depth_dump_requested() && samples == vk::SampleCountFlags::TYPE_8
}

#[derive(Clone, Copy)]
enum SurfaceSource<'a> {
    #[cfg(feature = "sdl")]
    Sdl(&'a sdl3::video::Window),
    #[cfg(windows)]
    Win32(isize),
    #[cfg(not(feature = "sdl"))]
    _Marker(std::marker::PhantomData<&'a ()>),
}

static PRESENT_MAILBOX: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// [Display] WindowMode=4 asks for VK_EXT_full_screen_exclusive.
static FULLSCREEN_EXCLUSIVE_REQUESTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_fullscreen_exclusive_requested(enabled: bool) {
    FULLSCREEN_EXCLUSIVE_REQUESTED.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

/// Present-mode preference set by the host.  The retail driver overwrites its
/// Mailbox flag with `UncappedFPS` at the end of hook setup, so the 32-bit
/// driver passes `Performance/Misc UncappedFPS` here: true selects
/// MAILBOX -> IMMEDIATE -> FIFO, false selects FIFO.
pub fn set_present_mode_mailbox(enabled: bool) {
    PRESENT_MAILBOX.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

fn present_mode_preference() -> bool {
    PRESENT_MAILBOX.load(std::sync::atomic::Ordering::Relaxed)
}

static FRAME_LIMIT_FPS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// `[Misc] FPSLimit` from vulkan.ini (retail logs "Frame rate: uncapped" when
/// `UncappedFPS` is on, in which case the limit is ignored).
pub fn set_frame_limit_fps(fps: u32) {
    FRAME_LIMIT_FPS.store(fps, std::sync::atomic::Ordering::Relaxed);
}

fn frame_limit_fps() -> u32 {
    FRAME_LIMIT_FPS.load(std::sync::atomic::Ordering::Relaxed)
}

static TRIPLE_BUFFER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// `[Misc] TripleBuffer` from vulkan.ini; retail logs its config as
/// "TRIPLE_BUFFER enabled=%u minImages=2 requestedImages=3".
pub fn set_triple_buffer(enabled: bool) {
    TRIPLE_BUFFER.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

fn triple_buffer_enabled() -> bool {
    TRIPLE_BUFFER.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn triple_buffer_active() -> bool {
    triple_buffer_enabled()
}

/// Retail 0x1002CF10: `[Display] AntiAliasing` 0/1/2/>=3 maps to
/// 1x/2x/4x/8x; missing key defaults to 4x in the caller.
fn retail_msaa_samples(value: i32) -> u32 {
    if value >= 3 {
        8
    } else if value == 2 {
        4
    } else if value == 1 {
        2
    } else {
        1
    }
}

/// True retail Vulkan frame1493 (ThrashVulkan/pass-verified) created 9/9
/// graphics pipelines with `blendEnable=1` (including the HUD pipelines and
/// all blend presets); there is no blend-disabled pipeline in the retail table.
/// The engine previously used `blendEnable = key.blend != 0`, inventing an off
/// pipeline for state 10 ALPHABLEND_ENABLE=0.  Retail selects blend factors by
/// preset (state 10/baseline remains enabled); keep blendEnable=1 for every
/// captured preset and let the factor table decide the result.
fn retail_blend_enable(_blend: u8) -> bool {
    true
}

/// Retail 0x100238B0: `[Display] AnisotropicFiltering` 0/1/2/3/>=4 maps to
/// 1x/2x/4x/8x/16x; missing key defaults to 4 (16x) in the caller.
fn retail_anisotropy_level(value: i32) -> u32 {
    if value >= 4 {
        4
    } else if value >= 0 {
        value as u32
    } else {
        0
    }
}

pub fn set_msaa_config(value: i32) {
    MSAA_LEVEL.store(value, std::sync::atomic::Ordering::Relaxed);
    MSAA_REQUEST.store(
        retail_msaa_samples(value),
        std::sync::atomic::Ordering::Relaxed,
    );
}

/// Current raw MSAA config (0..3 -> 1/2/4/8x), for `memory_journal` restore.
pub fn current_msaa_config() -> i32 {
    MSAA_LEVEL.load(std::sync::atomic::Ordering::Relaxed)
}

/// Current raw anisotropy config, for `memory_journal` restore.
pub fn current_anisotropy_config() -> i32 {
    ANISOTROPY_RAW_LEVEL.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn set_anisotropy_config(value: i32) {
    ANISOTROPY_RAW_LEVEL.store(value, std::sync::atomic::Ordering::Relaxed);
    ANISOTROPY_LEVEL.store(
        retail_anisotropy_level(value),
        std::sync::atomic::Ordering::Relaxed,
    );
}

fn draw_count_env() -> bool {
    static B: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *B.get_or_init(|| std::env::var("NFS4_DRAW_COUNT").is_ok())
}

fn draw_trace_path() -> Option<&'static str> {
    static PATH: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    PATH.get_or_init(|| std::env::var("NFS4_ACTUAL_DRAW_TRACE").ok())
        .as_deref()
}

fn draw_trace_frame_filter() -> Option<u64> {
    static FRAME: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    *FRAME.get_or_init(|| {
        std::env::var("NFS4_ACTUAL_DRAW_TRACE_FRAME")
            .ok()
            .and_then(|x| x.parse::<u64>().ok())
    })
}

mod depth_frame;
mod draw;
mod helpers;
mod init;
mod overlay;
mod state;
mod texture;
mod window;

use helpers::*;

#[cfg(test)]
mod tests {
    use super::{
        alternate_present_mode, choose_present_mode, desired_swapchain_images,
        overlay_composite_layers, overlay_layer_pass_mode, plan_overlay_completion,
        retail_anisotropy_level, retail_blend_enable, retail_mip_levels, retail_msaa_samples,
        OverlayFrameState, OverlayLayerPassMode, PastPresentationTimingGoogle, PresentPacingWindow,
        PresentTimingWindow, RenderPassPhase,
    };
    use ash::vk;

    #[test]
    fn mip_policy_matches_retail_sub_1002c1c0() {
        assert_eq!(retail_mip_levels(1, 1), 1);
        assert_eq!(retail_mip_levels(64, 64), 1);
        assert_eq!(retail_mip_levels(32, 256), 1);
        assert_eq!(retail_mip_levels(256, 32), 1);
        assert_eq!(retail_mip_levels(128, 128), 8);
        assert_eq!(retail_mip_levels(256, 256), 9);
        assert_eq!(retail_mip_levels(256, 128), 9);
        assert_eq!(retail_mip_levels(512, 512), 10);
    }

    #[test]
    fn retail_frame1493_pipelines_all_enable_blending() {
        // True retail frame1493: all 9 graphics pipelines created with
        // blendEnable=1 across every blend preset (standard, additive,
        // premultiplied HUD).  Engine must not create a blend-disabled
        // pipeline for key.blend == 0.
        for blend in 0u8..=4 {
            assert!(
                retail_blend_enable(blend),
                "pipeline blendEnable for {blend}"
            );
        }
    }

    #[test]
    fn present_mode_and_image_count_match_retail_100249e0() {
        let all = [
            vk::PresentModeKHR::FIFO,
            vk::PresentModeKHR::MAILBOX,
            vk::PresentModeKHR::IMMEDIATE,
        ];
        assert_eq!(
            choose_present_mode(&all, false).as_raw(),
            vk::PresentModeKHR::FIFO.as_raw()
        );
        assert_eq!(
            choose_present_mode(&all, true).as_raw(),
            vk::PresentModeKHR::MAILBOX.as_raw()
        );
        assert_eq!(
            choose_present_mode(
                &[vk::PresentModeKHR::FIFO, vk::PresentModeKHR::IMMEDIATE],
                true
            )
            .as_raw(),
            vk::PresentModeKHR::IMMEDIATE.as_raw()
        );
        assert_eq!(
            choose_present_mode(&[vk::PresentModeKHR::FIFO], true).as_raw(),
            vk::PresentModeKHR::FIFO.as_raw()
        );
        // FSE alternate retry: MAILBOX <-> IMMEDIATE when both are present.
        assert_eq!(
            alternate_present_mode(vk::PresentModeKHR::MAILBOX, &all).map(|m| m.as_raw()),
            Some(vk::PresentModeKHR::IMMEDIATE.as_raw())
        );
        assert_eq!(
            alternate_present_mode(vk::PresentModeKHR::IMMEDIATE, &all).map(|m| m.as_raw()),
            Some(vk::PresentModeKHR::MAILBOX.as_raw())
        );
        assert_eq!(
            alternate_present_mode(vk::PresentModeKHR::FIFO, &all).map(|m| m.as_raw()),
            None
        );
        assert_eq!(
            alternate_present_mode(
                vk::PresentModeKHR::MAILBOX,
                &[vk::PresentModeKHR::FIFO, vk::PresentModeKHR::MAILBOX]
            )
            .map(|m| m.as_raw()),
            None
        );
        let mut caps = vk::SurfaceCapabilitiesKHR::default();
        caps.min_image_count = 2;
        caps.max_image_count = 8;
        assert_eq!(
            desired_swapchain_images(&caps, vk::PresentModeKHR::MAILBOX, false),
            3
        );
        assert_eq!(
            desired_swapchain_images(&caps, vk::PresentModeKHR::MAILBOX, true),
            4
        );
        assert_eq!(
            desired_swapchain_images(&caps, vk::PresentModeKHR::FIFO, false),
            2
        );
        assert_eq!(
            desired_swapchain_images(&caps, vk::PresentModeKHR::FIFO, true),
            3
        );
        caps.min_image_count = 4;
        caps.max_image_count = 3;
        assert_eq!(
            desired_swapchain_images(&caps, vk::PresentModeKHR::FIFO, true),
            3
        );
    }

    #[test]
    fn quality_config_matches_retail_1002cf10_and_100238b0() {
        assert_eq!(retail_msaa_samples(0), 1);
        assert_eq!(retail_msaa_samples(1), 2);
        assert_eq!(retail_msaa_samples(2), 4);
        assert_eq!(retail_msaa_samples(3), 8);
        assert_eq!(retail_msaa_samples(8), 8);
        assert_eq!(retail_anisotropy_level(0), 0);
        assert_eq!(retail_anisotropy_level(1), 1);
        assert_eq!(retail_anisotropy_level(2), 2);
        assert_eq!(retail_anisotropy_level(3), 3);
        assert_eq!(retail_anisotropy_level(4), 4);
        assert_eq!(retail_anisotropy_level(16), 4);
        assert_eq!(retail_anisotropy_level(-1), 0);
    }

    #[test]
    fn overlay_layer_clear_load_selection_matches_retail_1002e030() {
        assert_eq!(overlay_layer_pass_mode(false), OverlayLayerPassMode::Clear);
        assert_eq!(overlay_layer_pass_mode(true), OverlayLayerPassMode::Load);

        let mut state = OverlayFrameState::default();
        // First entry into each layer in a frame clears; re-entry loads.
        assert_eq!(state.enter_layer(2), OverlayLayerPassMode::Clear);
        assert!(state.active);
        assert_eq!(state.current_layer, 2);
        assert!(!state.layer1_used);
        assert_eq!(state.enter_layer(1), OverlayLayerPassMode::Clear);
        assert!(state.layer1_used);
        assert_eq!(state.enter_layer(2), OverlayLayerPassMode::Load);
        assert_eq!(state.enter_layer(1), OverlayLayerPassMode::Load);
        state.finish_composite();
        assert!(!state.active);
        assert_eq!(state.current_layer, 0);
        assert!(!state.layer1_used);
        state.reset();
        assert_eq!(state.enter_layer(2), OverlayLayerPassMode::Clear);
    }

    #[test]
    fn overlay_composite_order_and_empty_composite_state_machine() {
        assert_eq!(overlay_composite_layers(true), &[1, 2]);
        assert_eq!(overlay_composite_layers(false), &[2]);

        // Main pass without overlay: close it and run an empty composite pass
        // (no layer draws) solely to reach PRESENT_SRC_KHR; content unchanged.
        let main = plan_overlay_completion(RenderPassPhase::Main, false);
        assert!(main.end_open_pass);
        assert!(main.run_composite_pass);
        assert!(!main.draw_layers);
        assert!(!main.draw_layer1);

        // Overlay pass: layer 2 always, layer 1 only when used and first.
        let layer2_only = plan_overlay_completion(RenderPassPhase::Overlay(2), false);
        assert!(layer2_only.end_open_pass);
        assert!(layer2_only.run_composite_pass);
        assert!(layer2_only.draw_layers);
        assert!(!layer2_only.draw_layer1);

        let both = plan_overlay_completion(RenderPassPhase::Overlay(2), true);
        assert!(both.draw_layers);
        assert!(both.draw_layer1);

        // Already closed (composite_overlay ran before end_frame) is a no-op.
        let closed = plan_overlay_completion(RenderPassPhase::Closed, false);
        assert!(!closed.end_open_pass);
        assert!(!closed.run_composite_pass);
        assert!(!closed.draw_layers);

        // An open composite pass is only closed, never re-created.
        let composite = plan_overlay_completion(RenderPassPhase::Composite, false);
        assert!(composite.end_open_pass);
        assert!(!composite.run_composite_pass);
        assert!(!composite.draw_layers);
    }

    #[test]
    fn present_timing_window_matches_retail_100229e0() {
        assert_eq!(size_of::<PastPresentationTimingGoogle>(), 40);
        let mut window = PresentTimingWindow::default();
        window.reset(1_000);
        let mut t = PastPresentationTimingGoogle::default();
        // Zero actual timestamps are ignored completely.
        window.record(&t);
        assert_eq!(window.actual_samples, 0);
        t.actual_present_time_ns = 100_000_000;
        t.present_margin_ns = 1_000_000;
        window.record(&t);
        assert_eq!(window.interval_count, 0);
        assert_eq!(window.actual_samples, 1);
        t.actual_present_time_ns = 116_666_667;
        t.present_margin_ns = 2_000_000;
        window.record(&t);
        t.actual_present_time_ns = 133_333_334;
        t.present_margin_ns = 3_000_000;
        window.record(&t);
        // Non-advancing timestamp still counts a margin sample but no interval.
        t.actual_present_time_ns = 133_333_334;
        t.present_margin_ns = 4_000_000;
        window.record(&t);
        assert_eq!(window.interval_count, 2);
        assert_eq!(window.actual_samples, 4);
        assert_eq!(window.margin_count, 4);
        // Less than 1 s: no log yet.
        assert!(window.maybe_log(999_999_999, 16_666_667).is_none());
        let line = window
            .maybe_log(1_000_001_000, 16_666_667)
            .expect("1 s window");
        assert_eq!(
            line,
            "[PRESENT_TIMING] actualSamples=4 actualHz=60.00 interval(us avg/min/max)=16666/16666/16666 margin(us avg)=2500 refresh(us)=16666"
        );
        // Window reset: last timestamp is cleared, so the next sample has no
        // interval until a second timestamp arrives.
        let mut fresh = PastPresentationTimingGoogle::default();
        fresh.actual_present_time_ns = 200_000_000;
        window.record(&fresh);
        assert_eq!(window.interval_count, 0);
        assert_eq!(window.actual_samples, 1);

        // No interval samples: retail prints the dedicated no-completed line.
        let mut empty = PresentTimingWindow::default();
        empty.reset(0);
        empty.window_start_ns = 1;
        let line = empty
            .maybe_log(1_000_000_001, 16_666_667)
            .expect("1 s window");
        assert_eq!(
            line,
            "[PRESENT_TIMING] no completed actual-present timestamps in this window."
        );
    }

    #[test]
    fn present_pacing_window_matches_retail_10025de0() {
        let mut pacing = PresentPacingWindow::default();
        pacing.window_start_ns = 1_000;
        pacing.record(0, 100_000, 150_000);
        pacing.record(0, 150_000, 250_000);
        pacing.record(2, 0, 0);
        pacing.record(-1, 0, 0);
        assert!(pacing.maybe_log(9_999_999, 10_000_000).is_none());
        let line = pacing
            .maybe_log(10_001_000, 10_000_000)
            .expect("1 s window");
        assert_eq!(
            line,
            "[PRESENT_PACING] completed=2 (2.00/s) timeouts=1 errors=1 wait(us avg/min/max)=7500/5000/10000"
        );
        // Counters reset after the log.
        assert_eq!(pacing.completed, 0);
        assert_eq!(pacing.timeouts, 0);
        assert_eq!(pacing.errors, 0);
    }

    #[test]
    fn thrash_shader_alpha_literals_match_true_retail_spirv() {
        // Round379: compare against the verified retail vulkana shader
        // (`E:/NFS4/drivers/vulkan/shader.frag.spv`, SHA-256 4f73fe0e...).
        // Its SPIR-V immediates: EQUAL/NOTEQUAL tolerance 0.00196078443
        // (0x3b008081), bit0 alpha threshold printed 0.00100000005, and the
        // gamma guard is only FUnordNotEqual(gamma, 1.0) (no gamma > 0).
        let wgsl = include_str!("../shaders/thrash.wgsl");
        assert!(wgsl.contains("<= 0.00196078443;"));
        assert!(wgsl.contains("> 0.00196078443;"));
        assert!(!wgsl.contains("0.00196;"));
        assert!(wgsl.contains("t.a <= 0.00100000005 || black"));
        assert!(wgsl.contains("if ne_unord(gamma, 1.0) {"));
        assert!(wgsl.contains("fn ne_unord(a: f32, b: f32) -> bool"));
        assert!(wgsl.contains("return !(a == b);"));
        assert!(!wgsl.contains("gamma > 0.0"));
        // `0.00100000005` is the exact decimal print of the same f32 as
        // `0.001`; spelling it out is source-parity only, not a numeric change.
        assert_eq!(0.001f32.to_bits(), 0.00100000005f32.to_bits());

        // Check the naga-compiled SPIR-V that the renderer actually loads:
        // the four retail OpKill sites stay, the old rounded epsilon is gone,
        // and the exact retail f32 immediates are present.
        let spv = include_bytes!(concat!(env!("OUT_DIR"), "/thrash.spv"));
        assert_eq!(spv.len() % 4, 0);
        let words: Vec<u32> = spv
            .chunks_exact(4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect();
        assert_eq!(words.first().copied(), Some(0x0723_0203));
        let mut kills = 0usize;
        let mut float_consts = Vec::new();
        let mut i = 5usize;
        while i < words.len() {
            let wc = words[i];
            let cnt = (wc >> 16) as usize;
            let op = wc & 0xffff;
            assert!(cnt != 0, "zero SPIR-V word count at {i}");
            if op == 252 {
                // OpKill
                kills += 1;
            }
            if op == 43 && cnt >= 4 {
                // OpConstant (encoding, result type, result id, literal)
                float_consts.push(words[i + 3]);
            }
            i += cnt;
        }
        assert_eq!(i, words.len(), "SPIR-V instruction stream must end cleanly");
        assert_eq!(kills, 4, "retail four-discard set must stay intact");
        assert!(float_consts.contains(&0x3b00_8081), "0.00196078443 missing");
        assert!(
            !float_consts.contains(&0x3b00_7358),
            "old 0.00196 still present"
        );
        assert!(
            float_consts.contains(&0x3a83_126f),
            "0.00100000005/0.001 missing"
        );
        assert!(float_consts.contains(&0x3ba3_d70a), "0.00499999989 missing");
    }

    #[test]
    fn thrash_shader_float_not_equal_is_unordered_for_nan() {
        // True retail vulkana SPIR-V has exactly five float `not equal`
        // comparisons (gamma at shader.frag.spvasm:444, fogDepthNear/Far at
        // :511/:518, fog near/far at :545/:552), all OpFUnordNotEqual
        // (opcode 183).  naga compiles WGSL `a != b` to ordered
        // OpFOrdNotEqual (182), which is false for NaN, so the WGSL uses
        // `!(a == b)` (OpFOrdEqual + OpLogicalNot) to get the unordered
        // truth table: NaN != anything is true.
        let wgsl = include_str!("../shaders/thrash.wgsl");
        assert_eq!(wgsl.matches("ne_unord(").count(), 6, "definition + 5 calls");
        assert!(wgsl.contains("ne_unord(near_depth, 0.0) || ne_unord(far_depth, 1.0)"));
        assert!(wgsl.contains("ne_unord(near, 0.0) || ne_unord(far, 1.0)"));
        assert!(wgsl.contains("if ne_unord(gamma, 1.0) {"));
        assert!(!wgsl.contains("!= 0.0"));
        assert!(!wgsl.contains("!= 1.0"));

        fn rust_unord_ne(a: f32, b: f32) -> bool {
            !(a == b)
        }
        assert!(rust_unord_ne(f32::NAN, 1.0));
        assert!(rust_unord_ne(1.0, f32::NAN));
        assert!(rust_unord_ne(f32::NAN, f32::NAN));
        assert!(rust_unord_ne(0.0, 1.0));
        assert!(!rust_unord_ne(0.0, -0.0));
        assert!(rust_unord_ne(f32::INFINITY, 1.0));
        assert!(!rust_unord_ne(f32::INFINITY, f32::INFINITY));

        let spv = include_bytes!(concat!(env!("OUT_DIR"), "/thrash.spv"));
        let words: Vec<u32> = spv
            .chunks_exact(4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect();
        let (mut ord_ne, mut unord_ne, mut logical_not, mut kills) =
            (0usize, 0usize, 0usize, 0usize);
        let mut i = 5usize;
        while i < words.len() {
            let cnt = (words[i] >> 16) as usize;
            let op = words[i] & 0xffff;
            match op {
                182 => ord_ne += 1,      // OpFOrdNotEqual
                183 => unord_ne += 1,    // OpFUnordNotEqual
                168 => logical_not += 1, // OpLogicalNot
                252 => kills += 1,       // OpKill
                _ => {}
            }
            i += cnt;
        }
        assert_eq!(ord_ne, 0, "WGSL `!=`/naga OpFOrdNotEqual must not remain");
        // Implemented by `!(a == b)` -> OpFOrdEqual + OpLogicalNot.
        assert!(logical_not >= 5, "negated equality lowering missing");
        assert_eq!(kills, 4, "retail four-discard set must stay intact");
        let _ = unord_ne;
    }
}
