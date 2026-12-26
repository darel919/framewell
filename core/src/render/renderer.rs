use crate::model::Renderer;
use serde::{Deserialize, Serialize};

const CHOICES: [Renderer; 4] = [
    Renderer::Auto,
    Renderer::Vulkan,
    Renderer::OpenGlEs,
    Renderer::Software,
];

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Choice {
    renderer: Renderer,
    available: bool,
    reason: Option<&'static str>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Effective {
    renderer: Renderer,
    reason: Option<&'static str>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Failure {
    offers_switch: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RendererRequest {
    pub renderer: Renderer,
}

pub fn unavailable_reason(renderer: Renderer) -> Option<&'static str> {
    match renderer {
        Renderer::Vulkan => Some("vulkanNotBuilt"),
        Renderer::Auto | Renderer::OpenGlEs | Renderer::Software => None,
    }
}

pub fn choices() -> Vec<Choice> {
    CHOICES
        .into_iter()
        .map(|renderer| {
            let reason = unavailable_reason(renderer);
            Choice {
                renderer,
                available: reason.is_none(),
                reason,
            }
        })
        .collect()
}

pub fn effective(requested: Renderer) -> Effective {
    let renderer = match requested {
        Renderer::Auto => Renderer::OpenGlEs,
        other => other,
    };
    Effective {
        renderer,
        reason: unavailable_reason(renderer),
    }
}

pub fn failure(failed: Renderer) -> Failure {
    Failure {
        offers_switch: failed != Renderer::Software,
    }
}
