use super::items::{Item, item};
use super::kotlin::{emit, file};

const ENGINE_TYPES: [&str; 4] = ["ClipMove", "ClipPlacement", "Edge", "TrimMode"];
const EDIT_TYPES: [&str; 2] = ["ProjectEdit", "TimelineEdit"];

pub fn generate(command: &str, ease: &str, model: &[Item]) -> String {
    let mut body = String::new();
    for name in ENGINE_TYPES {
        body.push_str(&emit(&item(command, name), model));
    }
    body.push_str(&emit(&item(ease, "EasePreset"), model));
    for name in EDIT_TYPES {
        body.push_str(&emit(&item(command, name), model));
    }
    file("app.framewell.engine", &["app.framewell.model.*"], &body)
}
