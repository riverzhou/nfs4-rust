//! Round-732 dedicated state-render tool library.
//!
//! Pipeline: standard `gold_state/tickNNN` numeric JSON → losslessly
//! converted legacy engine inputs → stock `nfs4` engine 4K screenshot →
//! exact RGBA pixel comparison against the gold-standard PNG.
//!
//! The binary is `nfs4-state-render`; see `docs/STATE_RENDER_TOOL.md`.

pub mod image;
pub mod legacy;
pub mod render;
pub mod resolve;
pub mod sha256;
pub mod statefs;
