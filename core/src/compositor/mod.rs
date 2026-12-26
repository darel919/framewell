mod blend;
mod frame;
mod grain;
mod interpolation;
mod layer;
pub mod motion;
mod sample;
mod shade;
mod stack;
mod transition;

pub use frame::Frame;
pub use interpolation::{MotionField, blend_pair, estimate, interpolate};
pub use layer::{Layer, Output};
pub use stack::{compose, compose_onto};
pub use transition::{ActiveTransition, fade_gain, progress_at};
