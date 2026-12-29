mod audio;
mod blend;
mod clip;
mod curve;
mod error;
mod integral;
mod source;
mod steps;

pub use audio::{AudioMapping, audio_mapping};
pub use blend::{FrameBlend, blend_wanted, frame_blend};
pub use clip::{
    blend_for_clip, can_reverse, has_reverse_picture, is_keyed, slipped_source, source_span,
    speed_at, speed_curve,
};
pub use curve::SpeedCurve;
pub use error::RetimeError;
pub use source::{TimedBlend, source_blend};
pub use steps::{SpeedStep, speed_steps};
