mod blend;
mod frame;
mod grain;
mod interpolation;
mod layer;
pub mod motion;
mod sample;
mod shade;
mod signal;
mod stack;
mod transition;

pub use frame::{Frame, Gamut};
pub use interpolation::{MotionField, blend_pair, estimate, interpolate};
pub use layer::{Domain, Layer, Output};
pub use stack::{compose, compose_onto, compose_onto_reporting};
pub use transition::{ActiveTransition, fade_gain, progress_at};

pub(crate) use signal::{InputWarnings, outside};
pub(crate) use stack::{compose_for_diagnostics, composite_sampled_onto};
