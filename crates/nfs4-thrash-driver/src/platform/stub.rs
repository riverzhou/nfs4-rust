//! Inert GPU / Win32 backend for non-Windows hosts.
//!
//! The driver's public API and CPU fallback are the same everywhere; the
//! real Vulkan and retail-game integration only exists on Windows.  These
//! stubs mirror the signatures of [`crate::gpu`] / [`crate::win32`] and
//! report "not handled" so the CPU path runs.

// Several stubs only exist to keep the same signature surface as the real
// Windows backend; not every one is called from shared code on non-Windows.
#![allow(dead_code)]

pub(crate) fn current_module_dir() -> Option<std::path::PathBuf> {
    None
}

/// No GPU backend on this host: the shared core must clear the CPU shadow
/// itself rather than treat a load-slide frame as captured.
pub(crate) fn capture_load_frame() -> bool {
    false
}

pub(crate) mod win32 {
    pub(crate) fn ensure_dpi_aware() {}
    pub(crate) fn is_window(_hwnd: isize) -> bool {
        false
    }
    pub(crate) fn set_window_config(
        _mode: i32,
        _monitor: i32,
        _width: i32,
        _height: i32,
        _x: i32,
        _y: i32,
    ) {
    }
    pub(crate) fn draw_cursor(_data: &mut [u8], _width: u32, _height: u32) {}
    pub(crate) fn present_shadow(_data: &[u8], _width: u32, _height: u32, _stretch: bool) -> bool {
        false
    }
}

pub(crate) mod gpu {
    pub(crate) fn clearwindow_pending_flags(_load_slide: bool) {}
    pub(crate) fn capture_load_frame() {}
    pub(crate) fn clearwindow() -> bool {
        false
    }
    pub(crate) fn clear_live_state706() {}
    pub(crate) fn clear_pending_flags() {}
    pub(crate) fn draw_line_caller(_a: usize, _b: usize, _caller: Option<usize>) -> bool {
        false
    }
    pub(crate) fn draw_linemesh(_count: u32, _verts: usize, _indices: usize) -> bool {
        false
    }
    pub(crate) fn draw_linemesh_caller(
        _count: u32,
        _verts: usize,
        _indices: usize,
        _caller: Option<usize>,
    ) -> bool {
        false
    }
    pub(crate) fn draw_linestrip_caller(
        _count: u32,
        _verts: usize,
        _caller: Option<usize>,
    ) -> bool {
        false
    }
    pub(crate) fn draw_quad(_a: usize, _b: usize, _c: usize, _d: usize) -> bool {
        false
    }
    pub(crate) fn draw_quad_caller(
        _a: usize,
        _b: usize,
        _c: usize,
        _d: usize,
        _caller: Option<usize>,
    ) -> bool {
        false
    }
    pub(crate) fn draw_quadmesh(_count: u32, _verts: usize, _indices: usize) -> bool {
        false
    }
    pub(crate) fn draw_quadmesh_caller(
        _count: u32,
        _verts: usize,
        _indices: usize,
        _caller: Option<usize>,
        _caller_ebp: usize,
    ) -> bool {
        false
    }
    pub(crate) fn draw_sprite(_obj: usize, _vertex: usize) -> bool {
        false
    }
    pub(crate) fn draw_sprite_caller(_obj: usize, _vertex: usize, _caller: Option<usize>) -> bool {
        false
    }
    pub(crate) fn draw_spritemesh(_count: u32, _verts: usize, _indices: usize) -> bool {
        false
    }
    pub(crate) fn draw_spritemesh_caller(
        _count: u32,
        _verts: usize,
        _indices: usize,
        _caller: Option<usize>,
    ) -> bool {
        false
    }
    pub(crate) fn draw_tri(_a: usize, _b: usize, _c: usize) -> bool {
        false
    }
    pub(crate) fn draw_tri_caller(_a: usize, _b: usize, _c: usize, _caller: Option<usize>) -> bool {
        false
    }
    pub(crate) fn draw_trifan(_count: u32, _verts: usize) -> bool {
        false
    }
    pub(crate) fn draw_trifan_caller(_count: u32, _verts: usize, _caller: Option<usize>) -> bool {
        false
    }
    pub(crate) fn draw_trimesh(_count: u32, _verts: usize, _indices: usize) -> bool {
        false
    }
    pub(crate) fn draw_trimesh_caller(
        _count: u32,
        _verts: usize,
        _indices: usize,
        _caller: Option<usize>,
    ) -> bool {
        false
    }
    pub(crate) fn draw_tristrip(_count: u32, _verts: usize) -> bool {
        false
    }
    pub(crate) fn draw_tristrip_caller(_count: u32, _verts: usize, _caller: Option<usize>) -> bool {
        false
    }
    pub(crate) fn getstate(_key: u32) -> Option<u32> {
        None
    }
    pub(crate) fn is_active() -> bool {
        false
    }
    pub(crate) fn maybe_clear_pending_mode_on_state(_key: u32, _caller: Option<(usize, usize)>) {}
    pub(crate) fn mode_size() -> (u32, u32) {
        (0, 0)
    }
    pub(crate) fn pageflip() -> bool {
        false
    }
    pub(crate) fn readrect(_x: u32, _y: u32, _w: u32, _h: u32, _pixels: usize) -> bool {
        false
    }
    pub(crate) fn request_swapchain_recreate() {}
    pub(crate) fn restore_reset() {}
    pub(crate) fn set_fps_limit_config(_fps: u32) {}
    pub(crate) fn set_frontend_stretch(_enabled: bool) {}
    pub(crate) fn set_mode_index(_index: u32) {}
    pub(crate) fn set_videomode(_w: u32, _h: u32) {}
    pub(crate) fn set_widescreen(_enabled: bool) {}
    pub(crate) fn setstate(_key: u32, _value: u32) -> bool {
        false
    }
    pub(crate) fn settexture(_handle: u32) -> bool {
        false
    }
    pub(crate) fn sync0_pending_mode(_caller: Option<(usize, usize)>) {}
    pub(crate) fn sync_wait_idle() {}
    pub(crate) fn talloc(_w: u32, _h: u32, _fmt: u32) -> Option<u32> {
        None
    }
    pub(crate) fn tfree(_handle: u32) -> bool {
        false
    }
    pub(crate) fn treset() -> bool {
        false
    }
    pub(crate) fn tupdate(_handle: u32, _pixels: usize, _palette: usize) -> bool {
        false
    }
    pub(crate) fn widescreen_enabled() -> bool {
        false
    }
    pub(crate) fn window(_index: u32) -> u32 {
        0
    }
}

pub(crate) fn present_current() {}
