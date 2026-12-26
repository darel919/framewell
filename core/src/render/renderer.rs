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
    pub renderer: Renderer,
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
    pub native_video: Option<bool>,
}

pub fn unavailable_reason(renderer: Renderer) -> Option<&'static str> {
    super::probe::reason(renderer)
}

fn choose(requested: Renderer, reason: impl Fn(Renderer) -> Option<&'static str>) -> Effective {
    let renderer = if requested.is_auto() {
        [Renderer::Vulkan, Renderer::OpenGlEs]
            .into_iter()
            .find(|&candidate| reason(candidate).is_none())
            .unwrap_or(Renderer::Software)
    } else {
        requested
    };
    Effective {
        renderer,
        reason: reason(renderer),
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
                reason: if renderer.is_auto() && effective(renderer).renderer == Renderer::Software
                {
                    Some("autoSoftware")
                } else {
                    reason
                },
            }
        })
        .collect()
}

pub fn effective(requested: Renderer) -> Effective {
    choose(requested, unavailable_reason)
}

pub fn preview(request: RendererRequest) -> Effective {
    let mut choice = effective(request.renderer);
    if choice.renderer == Renderer::Vulkan
        && request.native_video == Some(false)
        && choice.reason.is_none()
    {
        choice.reason = Some("unsupportedComposition");
    }
    choice
}

pub fn failure(failed: Renderer) -> Failure {
    Failure {
        offers_switch: failed != Renderer::Software,
    }
}

#[cfg(test)]
#[test]
fn auto_uses_only_passing_probes_and_never_overrides_an_explicit_choice() {
    use Renderer::*;
    assert_eq!(choose(Auto, |_| None).renderer, Vulkan);
    let skip_vulkan = |r| (r == Vulkan).then_some("probeCrash");
    assert_eq!(choose(Auto, skip_vulkan).renderer, OpenGlEs);
    let explicit = choose(Vulkan, skip_vulkan);
    assert_eq!(explicit.renderer, Vulkan);
    assert_eq!(explicit.reason, Some("probeCrash"));
    let neither = |r| matches!(r, Vulkan | OpenGlEs).then_some("probeFailed");
    assert_eq!(choose(Auto, neither).renderer, Software);
}
