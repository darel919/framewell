mod blend;
mod frame;
mod grain;
mod layer;
pub mod motion;
mod sample;
mod shade;
mod stack;
mod transition;

pub use frame::Frame;
pub use layer::{Layer, Output};
pub use stack::{compose, compose_onto};
pub use transition::{ActiveTransition, fade_gain, progress_at};
