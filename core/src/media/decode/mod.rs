//! Video decode for the preview and export paths. The decoded frames are RGBA straight alpha,
//! the same layout the compositor reads, so a decoded clip can be a layer.
//!
//! `yuv` is pure Rust and runs on any host. `native` talks to NDK MediaExtractor and
//! MediaCodec, so it only exists for Android builds.

pub mod yuv;

#[cfg(target_os = "android")]
pub mod native;
#[cfg(target_os = "android")]
pub mod window;
