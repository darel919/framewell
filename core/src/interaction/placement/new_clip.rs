use crate::model::{Clip, ClipKind, Generator, TextStyle, Us};

const OVERLAY_DURATION_US: Us = 3_000_000;
const GENERATOR_DURATION_US: Us = 5_000_000;

pub fn new_clip(kind: ClipKind, name: String, start_us: Us, generator: Option<Generator>) -> Clip {
    let duration_us = match kind {
        ClipKind::Generator => GENERATOR_DURATION_US,
        _ => OVERLAY_DURATION_US,
    };
    let text = (kind == ClipKind::Title).then(|| TextStyle {
        content: name.clone(),
        ..TextStyle::default()
    });
    Clip {
        kind,
        name,
        start_us,
        duration_us,
        text,
        generator,
        ..Clip::default()
    }
}
