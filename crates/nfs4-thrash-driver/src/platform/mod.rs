//! Platform boundary for the THRASH driver core.
//!
//! The driver API and CPU fallback are platform-neutral.  Windows compiles
//! the real Vulkan/retail implementation (`gpu`/`win32`); every other host
//! gets an inert backend with the same signatures so callers never need
//! per-call `cfg`.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub(crate) use windows::*;

#[cfg(not(windows))]
mod stub;
#[cfg(not(windows))]
pub(crate) use stub::*;
