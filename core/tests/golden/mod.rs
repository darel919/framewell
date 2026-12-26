mod case;
mod compose;
mod oracle;
mod pattern;
mod reference;
mod scenes;

use case::Case;

pub use case::check_probes;
pub use reference::{check_capture, check_stored, regenerate_requested};

pub fn cases() -> Vec<Case> {
    scenes::all()
}
