use super::EditError;
use crate::model::{Project, Renderer};
use crate::render::renderer::unavailable_reason;

const UNAVAILABLE: &str = "that renderer cannot run on this device yet";

pub fn set(project: &mut Project, renderer: Renderer) -> Result<(), EditError> {
    if unavailable_reason(renderer).is_some() {
        return Err(EditError::Invalid(UNAVAILABLE));
    }
    project.renderer = renderer;
    Ok(())
}
