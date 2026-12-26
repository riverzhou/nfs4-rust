//! Round706 debug-only hook: capture one frame with RenderDoc when the
//! process was launched under `renderdoccmd capture`.
//!
//! Used to diff our own pixel history against the retail same-run capture
//! (`build/recon/round706/oracle_probe*.py`).  It is completely inert unless
//! `NFS4_RENDERDOC_TRIGGER_FRAME=<n>` is set, and needs no extra crate: the
//! RenderDoc in-application API (renderdoc_app.h) is reached through
//! GetModuleHandleA/GetProcAddress.
//!
//! TriggerCapture() needs a window marked active via SetActiveWindow(), which
//! in turn wants the VkInstance dispatch pointer; StartFrameCapture(NULL,NULL)
//! wildcard-matches the single API/window instead, so that is what we use.

#[cfg(windows)]
pub fn maybe_trigger(frame: u64) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static ACTIVE: AtomicBool = AtomicBool::new(false);
    let Some(target) = std::env::var("NFS4_RENDERDOC_TRIGGER_FRAME")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
    else {
        return;
    };
    let starting = frame == target && !ACTIVE.load(Ordering::Relaxed);
    let ending = ACTIVE.load(Ordering::Relaxed) && frame > target;
    if !starting && !ending {
        return;
    }
    unsafe {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetModuleHandleA(name: *const u8) -> *mut core::ffi::c_void;
            fn LoadLibraryA(name: *const u8) -> *mut core::ffi::c_void;
            fn GetProcAddress(
                module: *mut core::ffi::c_void,
                name: *const u8,
            ) -> *mut core::ffi::c_void;
        }
        let mut module = GetModuleHandleA(b"renderdoc.dll\0".as_ptr());
        if module.is_null() {
            module = LoadLibraryA(b"renderdoc.dll\0".as_ptr());
        }
        if module.is_null() {
            log::warn!("renderdoc trigger: renderdoc.dll not loaded");
            return;
        }
        let get_api = GetProcAddress(module, b"RENDERDOC_GetAPI\0".as_ptr());
        if get_api.is_null() {
            log::warn!("renderdoc trigger: RENDERDOC_GetAPI not found");
            return;
        }
        type GetApi = unsafe extern "C" fn(i32, *mut *mut core::ffi::c_void) -> i32;
        let get_api: GetApi = std::mem::transmute(get_api);
        let mut api: *mut core::ffi::c_void = std::ptr::null_mut();
        let ok = get_api(10600, &mut api);
        if ok == 0 || api.is_null() {
            log::warn!("renderdoc trigger: GetAPI failed ({ok})");
            return;
        }
        // RENDERDOC_API_1_7_0 layout (renderdoc_app.h): function pointers in
        // declaration order.  SetCaptureFilePathTemplate = slot 11,
        // StartFrameCapture = slot 19, EndFrameCapture = slot 21.
        let slots = api as *const *const core::ffi::c_void;
        if starting {
            let set_path: Option<extern "C" fn(*const std::ffi::c_char)> =
                (!(*slots.add(11)).is_null()).then(|| std::mem::transmute(*slots.add(11)));
            if let (Some(set_path), Ok(path)) = (set_path, std::env::var("NFS4_RENDERDOC_PATH")) {
                let c = std::ffi::CString::new(path).unwrap_or_default();
                set_path(c.as_ptr());
            }
            let start: Option<extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void)> =
                (!(*slots.add(19)).is_null()).then(|| std::mem::transmute(*slots.add(19)));
            if let Some(start) = start {
                start(std::ptr::null_mut(), std::ptr::null_mut());
                ACTIVE.store(true, Ordering::Relaxed);
                log::info!("renderdoc trigger: StartFrameCapture at frame {frame}");
            }
        } else {
            let end: Option<extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> u32> =
                (!(*slots.add(21)).is_null()).then(|| std::mem::transmute(*slots.add(21)));
            if let Some(end) = end {
                let ok = end(std::ptr::null_mut(), std::ptr::null_mut());
                log::info!("renderdoc trigger: EndFrameCapture at frame {frame} -> {ok}");
            }
            ACTIVE.store(false, Ordering::Relaxed);
        }
    }
}

#[cfg(not(windows))]
pub fn maybe_trigger(_frame: u64) {}
