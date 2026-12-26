//! Windows backend: the real `gpu`/`win32` modules plus module-path lookup.

pub(crate) use crate::gpu;
pub(crate) use crate::win32;

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleExW(flags: u32, name: *const u16, module: *mut isize) -> i32;
    fn GetModuleFileNameW(module: isize, filename: *mut u16, size: u32) -> u32;
}

/// Directory of the currently loaded driver/host module.  Resolve the module
/// by function address (not by a hard-coded file name) so `vulkan.yaml` /
/// `vulkan.ini` next to `vulkan.dll` are found regardless of the artifact name.
pub(crate) fn current_module_dir() -> Option<std::path::PathBuf> {
    unsafe {
        let mut module: isize = 0;
        let addr = current_module_dir as *const () as usize as *const u16;
        // GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | UNCHANGED_REFCOUNT
        if GetModuleHandleExW(0x4 | 0x2, addr, &mut module) == 0 || module == 0 {
            return None;
        }
        let mut buf = [0u16; 260];
        let n = GetModuleFileNameW(module, buf.as_mut_ptr(), buf.len() as u32);
        if n == 0 || n as usize >= buf.len() {
            return None;
        }
        let path = std::path::PathBuf::from(String::from_utf16_lossy(&buf[..n as usize]));
        path.parent().map(|d| d.to_path_buf())
    }
}

/// Present the shadow buffer through Win32 (THRASH_pageflip's GPU path).
pub(crate) fn present_current() {
    {
        let (w, h, data, stretch) = {
            let s = crate::state().lock().unwrap();
            (
                s.width,
                s.height,
                s.shadows[s.current_window].clone(),
                s.stretch,
            )
        };
        let mut data = data;
        // The game hides the Windows cursor in menus and draws its own.  The
        // rasterizer renders that cursor as one software arrow aligned to the
        // presented content rect; the OS cursor stays hidden (no double arrow).
        crate::win32::draw_cursor(&mut data, w, h);
        crate::win32::present_shadow(&data, w, h, stretch);
    }
}

/// The GPU backend owns a detected load-slide frame (its pixels stay on
/// screen), so the shared driver core must skip its CPU clear.
pub(crate) fn capture_load_frame() -> bool {
    gpu::capture_load_frame();
    true
}
