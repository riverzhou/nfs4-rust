// The cache is consumed only by Renderer; in the headless no-SDL non-Windows
// tools build Renderer is not constructed (see renderer.rs). Scoped to this
// module rather than suppressing the whole crate.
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
//! Persistent `VkPipelineCache` support.
//!
//! WGSL is compiled offline to SPIR-V by `build.rs`; this module caches the
//! driver-specific pipeline binaries produced by the first
//! `vkCreateGraphicsPipelines` calls, so later runs do not repeat SPIR-V → GPU
//! ISA compilation.  The cache is only valid for the same Vulkan device/driver;
//! the driver validates its header UUID and ignores a foreign payload safely.
//!
//! Control with `NFS4_PIPELINE_CACHE`:
//! * unset → default `cache/pipeline_cache.bin` (relative to cwd)
//! * empty or `0` → disabled
//! * any other value → explicit file path
//!
//! The on-disk format is an application wrapper (`NFS4VKC2` magic, version,
//! u64 length, FNV-1a checksum) around the bytes returned by
//! `vkGetPipelineCacheData`.  There is no application-level size cap: the
//! header and file length are validated before the payload buffer is
//! allocated, and a mismatch is ignored without passing it to Vulkan.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::{Context, Result};
use ash::vk;

pub(crate) const DEFAULT_PATH: &str = "cache/pipeline_cache.bin";
// No application-level size cap: a driver is free to produce a large cache
// (e.g. many pipeline variants on a mobile GPU) and it will be preserved.
const FILE_MAGIC: &[u8; 8] = b"NFS4VKC2";
const FILE_VERSION: u32 = 2;
const HEADER_LEN: usize = 8 + 4 + 8 + 8;

/// Resolve the cache file path from `NFS4_PIPELINE_CACHE`.
pub(crate) fn configured_path() -> Option<PathBuf> {
    match std::env::var_os("NFS4_PIPELINE_CACHE") {
        Some(v) if v.is_empty() || v == "0" => None,
        Some(v) => Some(PathBuf::from(v)),
        None => Some(PathBuf::from(DEFAULT_PATH)),
    }
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn cache_header(payload_len: u64, checksum: u64) -> [u8; HEADER_LEN] {
    let mut header = [0u8; HEADER_LEN];
    header[..8].copy_from_slice(FILE_MAGIC);
    header[8..12].copy_from_slice(&FILE_VERSION.to_le_bytes());
    header[12..20].copy_from_slice(&payload_len.to_le_bytes());
    header[20..28].copy_from_slice(&checksum.to_le_bytes());
    header
}

/// Parse a wrapper header and return `(payload_len, checksum)`.
fn parse_cache_header(header: &[u8; HEADER_LEN]) -> Option<(u64, u64)> {
    if &header[..8] != FILE_MAGIC {
        return None;
    }
    if u32::from_le_bytes(header[8..12].try_into().ok()?) != FILE_VERSION {
        return None;
    }
    let payload_len = u64::from_le_bytes(header[12..20].try_into().ok()?);
    let checksum = u64::from_le_bytes(header[20..28].try_into().ok()?);
    if payload_len == 0 {
        return None;
    }
    Some((payload_len, checksum))
}

/// Read the wrapper header first, validate it against the file size, then
/// allocate/read exactly the payload once.  No application-level size cap is
/// applied; only ordinary files are opened (pre-checked before `File::open` to
/// avoid blocking on a FIFO/device at rest).
fn read_initial_data(path: &Path) -> Option<Vec<u8>> {
    // Check the path before opening: opening a FIFO read-only can block until
    // a writer appears, so reject non-regular files without touching them.
    match std::fs::metadata(path) {
        Ok(m) if !m.is_file() => {
            log::warn!(
                "[VULKAN] pipeline cache {} is not a regular file; ignoring",
                path.display()
            );
            return None;
        }
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(e) => {
            log::warn!(
                "[VULKAN] pipeline cache {} metadata failed: {e}",
                path.display()
            );
            return None;
        }
    }
    let mut file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) => {
            log::warn!(
                "[VULKAN] pipeline cache {} open failed: {e}",
                path.display()
            );
            return None;
        }
    };
    let file_len = match file.metadata() {
        Ok(m) if !m.is_file() => {
            log::warn!(
                "[VULKAN] pipeline cache {} is not a regular file; ignoring",
                path.display()
            );
            return None;
        }
        Ok(m) => m.len(),
        Err(e) => {
            log::warn!(
                "[VULKAN] pipeline cache {} metadata failed: {e}",
                path.display()
            );
            return None;
        }
    };
    let mut header = [0u8; HEADER_LEN];
    if file.read_exact(&mut header).is_err() {
        log::warn!(
            "[VULKAN] pipeline cache {} has no complete NFS4VKC header; ignoring",
            path.display()
        );
        return None;
    }
    let Some((payload_len, expected)) = parse_cache_header(&header) else {
        log::warn!(
            "[VULKAN] pipeline cache {} is not a current NFS4VKC file; ignoring",
            path.display()
        );
        return None;
    };
    let expected_file_len = (HEADER_LEN as u64).checked_add(payload_len);
    if expected_file_len != Some(file_len) {
        log::warn!(
            "[VULKAN] pipeline cache {} length {} does not match header; ignoring",
            path.display(),
            file_len
        );
        return None;
    }
    let Ok(payload_len_usize) = usize::try_from(payload_len) else {
        log::warn!(
            "[VULKAN] pipeline cache {} is too large for this address space; ignoring",
            path.display()
        );
        return None;
    };
    let mut payload = Vec::new();
    if payload.try_reserve_exact(payload_len_usize).is_err() {
        log::warn!(
            "[VULKAN] pipeline cache {} payload allocation failed; ignoring",
            path.display()
        );
        return None;
    }
    payload.resize(payload_len_usize, 0);
    if let Err(e) = file.read_exact(&mut payload) {
        log::warn!(
            "[VULKAN] pipeline cache {} read failed: {e}; ignoring",
            path.display()
        );
        return None;
    }
    if fnv1a64(&payload) != expected {
        log::warn!(
            "[VULKAN] pipeline cache {} checksum mismatch; ignoring",
            path.display()
        );
        return None;
    }
    Some(payload)
}

/// Create a `VkPipelineCache`, seeded from the validated payload at `path`.
/// Invalid/foreign cache data is ignored and an empty cache is used instead.
pub(crate) unsafe fn create(
    device: &ash::Device,
    path: Option<&Path>,
) -> Result<vk::PipelineCache> {
    if let Some(payload) = path.and_then(read_initial_data) {
        let info = vk::PipelineCacheCreateInfo::default().initial_data(&payload);
        match device.create_pipeline_cache(&info, None) {
            Ok(cache) => {
                log::info!(
                    "[VULKAN] pipeline cache loaded: {} ({} bytes)",
                    path.unwrap().display(),
                    payload.len()
                );
                return Ok(cache);
            }
            Err(e) => {
                log::warn!(
                    "[VULKAN] pipeline cache {} rejected by driver ({e}); creating empty cache",
                    path.unwrap().display()
                );
            }
        }
    }
    let info = vk::PipelineCacheCreateInfo::default();
    device
        .create_pipeline_cache(&info, None)
        .context("vkCreatePipelineCache")
}

#[cfg(windows)]
fn replace_file(tmp: &Path, path: &Path) -> std::io::Result<()> {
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

#[cfg(not(windows))]
fn replace_file(tmp: &Path, path: &Path) -> std::io::Result<()> {
    std::fs::rename(tmp, path)
}

/// Write through a uniquely-named temp file plus atomic replace so concurrent
/// writers (or a crash mid-write) never leave a truncated cache at `path`.
fn write_cache_atomically(path: &Path, payload: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("pipeline_cache");
    let tmp = path.with_file_name(format!(
        ".{name}.{}.{}.tmp",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let result = (|| {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)?;
        let header = cache_header(payload.len() as u64, fnv1a64(payload));
        file.write_all(&header)?;
        file.write_all(payload)?;
        file.sync_all()?;
        drop(file);
        replace_file(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// Persist the driver's current cache data.  Failure is non-fatal: the game
/// keeps running and simply recompiles pipelines next launch.
pub(crate) unsafe fn save(device: &ash::Device, cache: vk::PipelineCache, path: Option<&Path>) {
    let Some(path) = path else {
        return;
    };
    if cache == vk::PipelineCache::null() {
        return;
    }
    match device.get_pipeline_cache_data(cache) {
        Ok(payload) if payload.is_empty() => {}
        Ok(payload) => match write_cache_atomically(path, &payload) {
            Ok(()) => log::info!(
                "[VULKAN] pipeline cache saved: {} ({} bytes)",
                path.display(),
                payload.len()
            ),
            Err(e) => log::warn!(
                "[VULKAN] pipeline cache save {} failed: {e}",
                path.display()
            ),
        },
        Err(e) => log::warn!("[VULKAN] get_pipeline_cache_data failed: {e}"),
    }
}

/// Destroy the pipeline cache.  Pipelines that were created from it may outlive
/// it; Renderer destroys the cache after its pipelines/command pools.
pub(crate) unsafe fn destroy(device: &ash::Device, cache: vk::PipelineCache) {
    if cache != vk::PipelineCache::null() {
        device.destroy_pipeline_cache(cache, None);
    }
}

/// Keeps a newly created cache alive across `Renderer::new_inner`'s fallible
/// initialization.  On early error it destroys the cache; on success the
/// Renderer takes ownership with [`Self::disarm`].
pub(crate) struct LifetimeGuard<'a> {
    device: &'a ash::Device,
    cache: vk::PipelineCache,
    armed: bool,
}

impl<'a> LifetimeGuard<'a> {
    pub(crate) fn new(device: &'a ash::Device, cache: vk::PipelineCache) -> Self {
        Self {
            device,
            cache,
            armed: true,
        }
    }

    pub(crate) fn disarm(&mut self) -> vk::PipelineCache {
        self.armed = false;
        self.cache
    }
}

impl Drop for LifetimeGuard<'_> {
    fn drop(&mut self) {
        if self.armed {
            unsafe {
                destroy(self.device, self.cache);
            }
        }
    }
}
