mod argb;
mod comparison;
pub(super) mod cover;
mod decoded;
mod diagnostics;
mod frame;
#[cfg(any(target_os = "android", test))]
pub(crate) mod inspection;
mod observe;
pub mod plan;
pub mod preview;
#[cfg(any(target_os = "android", test))]
pub(crate) mod program_words;
mod source;

pub use argb::{argb_from_frame, frame_from_argb};
#[cfg(target_os = "android")]
pub(crate) use comparison::comparison_pixels;
pub use comparison::{
    Comparison, ComparisonMode, ComparisonRequest, compare_master_change, comparison_size, compose,
    proposed_master,
};
pub use diagnostics::render_diagnostics;
pub use frame::{
    render_delivery_observed, render_frame, render_frame_at, render_frame_observed,
    render_preview_at,
};
#[cfg(target_os = "android")]
pub(crate) use program_words::program_words;
pub use source::FrameSource;
pub(crate) use source::SourceFrame;
